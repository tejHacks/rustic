//! A lesson is one real Rust file. Its `//!` header holds the title and the
//! explanation; everything after the header is the code shown in the editor.

use std::path::Path;
use std::{fs, io};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub stage: String,
    /// The same idea for someone who knows React.
    pub react: String,
    /// Things to change in the code.
    pub tries: Vec<String>,
    pub text: Vec<String>,
    pub code: String,
}

pub fn load(dir: &Path) -> io::Result<Vec<Lesson>> {
    let mut paths: Vec<_> = fs::read_dir(dir)?.map(|e| e.map(|e| e.path())).collect::<Result<_, _>>()?;
    paths.retain(|p| p.extension().is_some_and(|e| e == "rs"));
    paths.sort();
    paths
        .iter()
        .map(|path| {
            let id = path.file_stem().unwrap_or_default().to_string_lossy();
            parse(&id, &fs::read_to_string(path)?).map_err(|e| io::Error::other(format!("{}: {e}", path.display())))
        })
        .collect()
}

fn parse(id: &str, source: &str) -> Result<Lesson, String> {
    let (mut title, mut stage, mut react) = (None, None, None);
    let (mut tries, mut text) = (Vec::new(), vec![String::new()]);
    let header = source.lines().take_while(|l| l.starts_with("//!")).count();
    for line in source.lines().take(header) {
        let line = line.trim_start_matches("//!").trim();
        match line.split_once(": ") {
            Some(("title", value)) => title = Some(value.to_string()),
            Some(("stage", value)) => stage = Some(value.to_string()),
            Some(("react", value)) => react = Some(value.to_string()),
            Some(("try", value)) => tries.push(value.to_string()),
            _ if line.is_empty() => text.push(String::new()),
            _ => {
                let paragraph = text.last_mut().expect("starts with one paragraph");
                if !paragraph.is_empty() {
                    paragraph.push(' ');
                }
                paragraph.push_str(line);
            }
        }
    }
    text.retain(|p| !p.is_empty());
    let code: Vec<_> = source.lines().skip(header).collect();
    Ok(Lesson {
        id: id.to_string(),
        title: title.ok_or("missing title")?,
        stage: stage.ok_or("missing stage")?,
        react: react.ok_or("missing react")?,
        tries,
        text,
        code: format!("{}\n", code.join("\n").trim()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::{Mode, run};

    fn all() -> Vec<Lesson> {
        load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../lessons")).unwrap()
    }

    #[test]
    fn header_and_code_are_separated() {
        let l = parse("x", "//! title: Hi\n//! stage: Basics\n//! react: Like JSX\n//! try: This\n//!\n//! One\n//! two.\n//!\n//! Three.\n\nfn main() {}\n").unwrap();
        assert_eq!((l.title.as_str(), l.code.as_str()), ("Hi", "fn main() {}\n"));
        assert_eq!(l.text, ["One two.", "Three."]);
        assert_eq!(l.tries, ["This"]);
        assert!(parse("x", "fn main() {}").is_err());
    }

    /// The course can't ship an example that doesn't work.
    #[tokio::test(flavor = "multi_thread")]
    async fn every_lesson_compiles_cleanly_and_runs() {
        let mut jobs = tokio::task::JoinSet::new();
        for lesson in all() {
            jobs.spawn(async move {
                let out = run(&lesson.code, Mode::Run).await.unwrap();
                (lesson, out)
            });
        }
        let mut problems = Vec::new();
        while let Some(done) = jobs.join_next().await {
            let (lesson, out) = done.unwrap();
            let complete = !lesson.tries.is_empty() && !lesson.text.is_empty() && !out.stdout.is_empty();
            if !(out.success && complete && out.stderr.is_empty()) {
                problems.push(format!("{}:\n{}{}", lesson.id, out.stdout, out.stderr));
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[tokio::test]
    async fn lessons_with_tests_pass_them() {
        for lesson in all().into_iter().filter(|l| l.code.contains("#[test]")) {
            let out = run(&lesson.code, Mode::Test).await.unwrap();
            assert!(out.success, "{}:\n{}", lesson.id, out.stdout);
        }
    }
}
