use std::io::{self, BufWriter, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use seek::{Query, search};

const HELP: &str = "seek: fast text search

USAGE:   seek <text> [folder] [--ext rs]

Lowercase text ignores case. Any capital letter makes the search exact.
Hidden files, target and node_modules are skipped.";

struct Args {
    query: Query,
    root: PathBuf,
    extension: Option<String>,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let (mut words, mut extension) = (Vec::new(), None);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--ext" => extension = Some(args.next().ok_or("--ext needs a value, such as rs")?.trim_start_matches('.').to_string()),
            flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
            _ => words.push(arg),
        }
    }
    let mut words = words.into_iter();
    let query = words.next().and_then(|q| Query::new(&q)).ok_or("tell me what to look for")?;
    let root = words.next().unwrap_or_else(|| ".".into()).into();
    if words.next().is_some() {
        return Err("too many words; put quotes around a phrase".into());
    }
    Ok(Args { query, root, extension })
}

fn main() -> ExitCode {
    if std::env::args().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    let args = match parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(problem) => {
            eprintln!("seek: {problem}\n\n{HELP}");
            return ExitCode::from(2);
        }
    };
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1), // like grep: nothing found
        // `seek x | head` closes the pipe early. That's not a failure.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("seek: {}: {e}", args.root.display());
            ExitCode::from(2)
        }
    }
}

fn run(args: &Args) -> io::Result<bool> {
    let started = Instant::now();
    let report = search(&args.root, &args.query, args.extension.as_deref())?;
    let color = io::stdout().is_terminal();
    let paint = |code: &str, text: &str| if color { format!("\x1b[{code}m{text}\x1b[0m") } else { text.to_string() };

    let mut out = BufWriter::new(io::stdout().lock());
    let mut total = 0;
    for file in &report.files {
        writeln!(out, "{}", paint("1;35", &file.path.display().to_string()))?;
        for hit in &file.hits {
            total += hit.ranges.len();
            write!(out, "{:>5}  ", hit.line)?;
            let mut at = 0;
            for range in &hit.ranges {
                write!(out, "{}{}", &hit.text[at..range.start], paint("1;33", &hit.text[range.clone()]))?;
                at = range.end;
            }
            writeln!(out, "{}", &hit.text[at..])?;
        }
    }
    writeln!(out, "\n{total} matches in {} of {} files, {:.1?}", report.files.len(), report.searched, started.elapsed())?;
    out.flush()?;
    Ok(total > 0)
}
