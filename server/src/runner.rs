//! Compiles and runs one Rust file, with limits on time and output.

use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;
use tokio::sync::Semaphore;
use tokio::time::timeout;

const COMPILE_LIMIT: Duration = Duration::from_secs(30);
const RUN_LIMIT: Duration = Duration::from_secs(5);
const MAX_OUTPUT: u64 = 64 * 1024;
/// Compiling is heavy, so only a few run at once and the rest wait their turn.
/// The tests compile hundreds of programs, so they may use more.
static SLOTS: Semaphore = Semaphore::const_new(if cfg!(test) { 8 } else { 4 });

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Run,
    Test,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Output {
    pub success: bool,
    pub compiled: bool,
    pub stdout: String,
    pub stderr: String,
    pub compile_ms: u128,
    pub run_ms: u128,
}

pub async fn run(code: &str, mode: Mode) -> std::io::Result<Output> {
    let _slot = SLOTS.acquire().await.expect("the semaphore is never closed");
    let dir = tempfile::tempdir()?; // deleted when this function ends
    let program = dir.path().join("program");
    tokio::fs::write(dir.path().join("main.rs"), code).await?;

    let mut rustc = Command::new("rustc");
    rustc.args(["--edition", "2024", "-C", "debuginfo=0", "main.rs", "-o"]).arg(&program);
    if matches!(mode, Mode::Test) {
        rustc.arg("--test");
    }
    let started = Instant::now();
    let built = limited(rustc.current_dir(dir.path()), COMPILE_LIMIT, "The compiler").await?;
    let compile_ms = started.elapsed().as_millis();
    if !built.success {
        return Ok(Output { success: false, compiled: false, stdout: built.stdout, stderr: built.stderr, compile_ms, run_ms: 0 });
    }

    let started = Instant::now();
    let ran = limited(sandboxed(&program).current_dir(dir.path()), RUN_LIMIT, "Your program").await?;
    Ok(Output {
        success: ran.success,
        compiled: true,
        stdout: ran.stdout,
        stderr: built.stderr + &ran.stderr, // compiler warnings first
        compile_ms,
        run_ms: started.elapsed().as_millis(),
    })
}

/// On a Mac, programs run without network access and can't change your files.
fn sandboxed(program: &Path) -> Command {
    if cfg!(target_os = "macos") {
        let mut command = Command::new("/usr/bin/sandbox-exec");
        command.args(["-p", "(version 1)(allow default)(deny network*)(deny file-write*)(allow file-write* (literal \"/dev/null\"))"]).arg(program);
        command
    } else {
        Command::new(program)
    }
}

struct Finished {
    success: bool,
    stdout: String,
    stderr: String,
}

async fn limited(command: &mut Command, limit: Duration, who: &str) -> std::io::Result<Finished> {
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true).spawn()?;
    let (out, err) = (child.stdout.take().expect("piped"), child.stderr.take().expect("piped"));
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let work = async {
        tokio::try_join!(read(out, &mut stdout), read(err, &mut stderr))?;
        child.wait().await
    };
    let result = timeout(limit, work).await;
    let (success, note) = match result {
        Ok(status) => {
            let status = status?;
            let cut = stdout.len() as u64 == MAX_OUTPUT || stderr.len() as u64 == MAX_OUTPUT;
            (status.success(), cut.then(|| format!("{who} printed too much, so the rest was cut off.")))
        }
        Err(_) => {
            child.kill().await?;
            (false, Some(format!("{who} was stopped after {} seconds. Is there a loop that never ends?", limit.as_secs())))
        }
    };
    let mut stderr = String::from_utf8_lossy(&stderr).into_owned();
    if let Some(note) = note {
        stderr.push_str(&format!("\n{note}\n"));
    }
    Ok(Finished { success, stdout: String::from_utf8_lossy(&stdout).into_owned(), stderr })
}

/// Reads up to the limit. Dropping the pipe then stops a program that keeps printing.
async fn read(pipe: impl AsyncRead + Unpin, into: &mut Vec<u8>) -> std::io::Result<()> {
    pipe.take(MAX_OUTPUT).read_to_end(into).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn reports_compile_errors() {
        let out = run("fn main() { let x: i32 = \"no\"; }", Mode::Run).await.unwrap();
        assert!(!out.compiled && out.stderr.contains("mismatched types"));
    }

    #[tokio::test]
    async fn stops_endless_programs() {
        let quiet = run("fn main() { loop {} }", Mode::Run).await.unwrap();
        assert!(!quiet.success && quiet.stderr.contains("stopped after 5 seconds"));
        let noisy = run("fn main() { loop { println!(\"x\") } }", Mode::Run).await.unwrap();
        assert!(!noisy.success && noisy.stdout.len() as u64 == MAX_OUTPUT);
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn programs_cannot_write_files_or_use_the_network() {
        let code = r#"fn main() {
            println!("{} {}", std::fs::write("made.txt", "x").is_err(), std::net::TcpListener::bind("127.0.0.1:0").is_err());
        }"#;
        assert_eq!(run(code, Mode::Run).await.unwrap().stdout, "true true\n");
    }
}
