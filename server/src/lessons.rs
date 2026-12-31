//! A lesson is one Markdown file. The top part teaches; each `# Exercise:` after
//! it is something to write, with checks that say whether it works.
//! The format is explained in docs/lessons.md.

use std::path::Path;
use std::{fs, io};

use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub stage: String,
    /// A bigger build that uses the lessons before it.
    pub project: bool,
    /// What you can do afterwards.
    pub goals: Vec<String>,
    /// The same idea for someone who knows React.
    pub react: Option<String>,
    pub blocks: Vec<Block>,
    pub exercises: Vec<Exercise>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Block {
    Text { text: String },
    Heading { text: String },
    List { items: Vec<String> },
    Note { text: String },
    Question { text: String, answer: String },
    Diagram { text: String },
    /// A whole program and what it prints. `fails` marks one that is broken on purpose.
    Code { code: String, output: String, fails: bool },
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Exercise {
    pub title: String,
    pub blocks: Vec<Block>,
    pub hints: Vec<String>,
    pub start: String,
    pub solution: String,
    /// What the program must print, for exercises without checks.
    pub prints: Option<String>,
    /// The name of each check, in the order of the tests below.
    pub checks: Vec<String>,
    /// A Rust module of tests that goes under the learner's code.
    pub tests: String,
    /// The starting code doesn't compile, on purpose.
    #[serde(skip)]
    pub broken: bool,
}

pub fn load(dir: &Path) -> io::Result<Vec<Lesson>> {
    let mut paths: Vec<_> = fs::read_dir(dir)?.map(|e| e.map(|e| e.path())).collect::<Result<_, _>>()?;
    paths.retain(|p| p.extension().is_some_and(|e| e == "md"));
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
    let mut lesson = Lesson { id: id.to_string(), ..Lesson::default() };
    let mut lines = source.lines().peekable();

    // The header: a title, then `name: value` lines up to the first empty line.
    let title = lines.next().and_then(|l| l.strip_prefix("# ")).ok_or("the first line must be `# Title`")?;
    lesson.project = title.starts_with("Project: ");
    lesson.title = title.trim_start_matches("Project: ").to_string();
    for line in lines.by_ref().take_while(|l| !l.is_empty()) {
        match line.split_once(": ") {
            Some(("stage", value)) => lesson.stage = value.to_string(),
            Some(("learn", value)) => lesson.goals.push(value.to_string()),
            Some(("react", value)) => lesson.react = Some(value.to_string()),
            _ => return Err(format!("unknown header line: {line}")),
        }
    }
    if lesson.stage.is_empty() {
        return Err("missing `stage:`".into());
    }

    while let Some(line) = lines.next() {
        if let Some(title) = line.strip_prefix("# Exercise: ") {
            lesson.exercises.push(Exercise { title: title.to_string(), ..Exercise::default() });
        } else if let Some(kind) = line.strip_prefix("```") {
            let body: Vec<_> = lines.by_ref().take_while(|l| *l != "```").collect();
            let body = body.join("\n") + "\n";
            fenced(&mut lesson, kind, body)?;
        } else if !line.is_empty() {
            // Lines up to an empty line or a special one belong together.
            let mut part = vec![line];
            while let Some(next) = lines.next_if(|l| !l.is_empty() && !l.starts_with("```")) {
                part.push(next);
            }
            prose(&mut lesson, &part)?;
        }
    }
    if let Some(bad) = lesson.exercises.iter().find(|e| e.start.is_empty() || e.solution.is_empty() || (e.tests.is_empty() && e.prints.is_none())) {
        return Err(format!("`{}` needs start, solution, and check or prints", bad.title));
    }
    Ok(lesson)
}

/// Text goes to the exercise being read, or to the lesson before the first one.
fn blocks(lesson: &mut Lesson) -> &mut Vec<Block> {
    match lesson.exercises.last_mut() {
        Some(exercise) => &mut exercise.blocks,
        None => &mut lesson.blocks,
    }
}

fn prose(lesson: &mut Lesson, part: &[&str]) -> Result<(), String> {
    let first = part[0];
    if let Some(hint) = first.strip_prefix("hint: ") {
        let exercise = lesson.exercises.last_mut().ok_or("a hint outside an exercise")?;
        exercise.hints.push(hint.to_string());
        exercise.hints.extend(part[1..].iter().map(|l| l.trim_start_matches("hint: ").to_string()));
        return Ok(());
    }
    let block = if let Some(text) = first.strip_prefix("## ") {
        Block::Heading { text: text.to_string() }
    } else if first.starts_with("- ") {
        Block::List { items: part.iter().map(|l| l.trim_start_matches("- ").to_string()).collect() }
    } else if first.starts_with("> ") {
        Block::Note { text: part.iter().map(|l| l.trim_start_matches("> ")).collect::<Vec<_>>().join(" ") }
    } else if let Some(text) = first.strip_prefix("? ") {
        let answer = part.get(1).and_then(|l| l.strip_prefix("= ")).ok_or(format!("`{text}` needs an `= answer` line"))?;
        Block::Question { text: text.to_string(), answer: answer.to_string() }
    } else {
        Block::Text { text: part.join(" ") }
    };
    blocks(lesson).push(block);
    Ok(())
}

fn fenced(lesson: &mut Lesson, kind: &str, body: String) -> Result<(), String> {
    match (kind, lesson.exercises.last_mut()) {
        ("start" | "start broken", Some(exercise)) => (exercise.start, exercise.broken) = (body, kind == "start broken"),
        ("solution", Some(exercise)) => exercise.solution = body,
        ("prints", Some(exercise)) => exercise.prints = Some(body),
        ("check", Some(exercise)) => (exercise.checks, exercise.tests) = checks(&body)?,
        ("text", _) => blocks(lesson).push(Block::Diagram { text: body }),
        ("rust" | "rust fails", _) => blocks(lesson).push(Block::Code { code: body, output: String::new(), fails: kind == "rust fails" }),
        ("output", _) => match blocks(lesson).last_mut() {
            Some(Block::Code { output, .. }) => *output = body,
            _ => return Err("```output must follow ```rust".into()),
        },
        _ => return Err(format!("unknown block: ```{kind}")),
    }
    Ok(())
}

/// Turns lines like `adds two numbers: add(1, 2) => 3` into Rust tests.
fn checks(body: &str) -> Result<(Vec<String>, String), String> {
    let mut names = Vec::new();
    let mut tests = String::from("\n#[cfg(test)]\nmod rustic_checks {\n    use super::*;\n");
    for (i, line) in body.lines().filter(|l| !l.is_empty()).enumerate() {
        let (name, rest) = line.split_once(": ").ok_or(format!("a check needs a name: {line}"))?;
        let (call, want) = rest.rsplit_once(" => ").ok_or(format!("a check needs ` => `: {line}"))?;
        names.push(name.to_string());
        tests.push_str(&format!(
            "    #[test]\n    fn check_{i}() {{\n        match (&({call}), &({want})) {{\n            (got, want) => assert!(*got == *want, \"{{}}\\nshould give {{:?}}\\nbut gave    {{:?}}\", {call:?}, want, got),\n        }}\n    }}\n"
        ));
    }
    tests.push_str("}\n");
    Ok((names, tests))
}

/// The learner's code with the checks under it. The web app does the same.
#[cfg(test)]
fn with_checks(code: &str, exercise: &Exercise) -> String {
    format!("#![allow(unused)] {code}{}", exercise.tests)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::{Mode, run};
    use tokio::task::JoinSet;

    fn all() -> Vec<Lesson> {
        load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../lessons")).unwrap()
    }

    async fn no_problems(mut jobs: JoinSet<Option<String>>) {
        let mut problems = Vec::new();
        while let Some(done) = jobs.join_next().await {
            problems.extend(done.unwrap());
        }
        assert!(problems.is_empty(), "{}", problems.join("\n\n"));
    }

    #[test]
    fn reads_every_kind_of_block() {
        let source = "# Hi\nstage: Basics\nlearn: say hi\n\nOne\ntwo.\n\n## Part\n\n- a\n- b\n\n> Careful\n> now.\n\n? Why?\n= Because.\n\n```rust\nfn main() {}\n```\n```output\nhi\n```\n\n# Exercise: Add\nDo it.\n\nhint: plus\n\n```start\nx\n```\n```solution\ny\n```\n```check\nadds: add(1, 2) => 3\n```\n";
        let l = parse("x", source).unwrap();
        assert_eq!((l.title.as_str(), l.goals.len(), l.project), ("Hi", 1, false));
        assert_eq!(l.blocks[0], Block::Text { text: "One two.".into() });
        assert_eq!(l.blocks[2], Block::List { items: vec!["a".into(), "b".into()] });
        assert_eq!(l.blocks[3], Block::Note { text: "Careful now.".into() });
        assert_eq!(l.blocks[5], Block::Code { code: "fn main() {}\n".into(), output: "hi\n".into(), fails: false });
        let e = &l.exercises[0];
        assert_eq!((e.hints.len(), e.checks.as_slice()), (1, &["adds".to_string()][..]));
        assert!(e.tests.contains("add(1, 2)"));
        assert!(parse("x", "no title").is_err());
        assert!(parse("x", "# T\nstage: S\n\n# Exercise: E\n").is_err());
    }

    #[test]
    fn every_lesson_teaches_and_gives_practice() {
        for l in all() {
            assert!(!l.goals.is_empty(), "{}: no goals", l.id);
            assert!(l.exercises.len() >= if l.project { 1 } else { 3 }, "{}: too few exercises", l.id);
            assert!(l.exercises.iter().all(|e| !e.hints.is_empty()), "{}: an exercise has no hint", l.id);
            let samples = l.blocks.iter().filter(|b| matches!(b, Block::Code { .. })).count();
            assert!(l.project || samples >= 3, "{}: too few samples", l.id);
        }
    }

    /// Every sample prints exactly what the lesson says, or fails the way it says.
    #[tokio::test(flavor = "multi_thread")]
    async fn samples_do_what_the_lesson_says() {
        let mut jobs = JoinSet::new();
        for l in all() {
            for block in l.blocks.into_iter().chain(l.exercises.into_iter().flat_map(|e| e.blocks)) {
                let Block::Code { code, output, fails } = block else { continue };
                let id = l.id.clone();
                jobs.spawn(async move {
                    let out = run(&code, Mode::Run).await.unwrap();
                    let good = if fails {
                        !out.success && !output.trim().is_empty() && out.stderr.contains(output.trim())
                    } else {
                        out.success && out.stderr.is_empty() && out.stdout == output
                    };
                    (!good).then(|| format!("{id}\n{code}\n--- printed\n{}{}", out.stdout, out.stderr))
                });
            }
        }
        no_problems(jobs).await;
    }

    /// Every solution passes, and no exercise is finished before you start. Starting code
    /// compiles too, unless it's marked, so beginners don't meet an error we didn't mean.
    #[tokio::test(flavor = "multi_thread")]
    async fn exercises_can_be_solved() {
        let mut jobs = JoinSet::new();
        for l in all() {
            for e in l.exercises {
                for (code, solved) in [(e.solution.clone(), true), (e.start.clone(), false)] {
                    let (e, id) = (e.clone(), l.id.clone());
                    jobs.spawn(async move {
                        let plain = run(&code, Mode::Run).await.unwrap();
                        let mut good = plain.success && plain.stderr.is_empty();
                        let mut said = plain.stdout.clone() + &plain.stderr;
                        let mut compiled = plain.compiled;
                        if let Some(prints) = &e.prints {
                            good &= plain.stdout == *prints;
                        }
                        if !e.tests.is_empty() {
                            let checked = run(&with_checks(&code, &e), Mode::Test).await.unwrap();
                            good = checked.success && (good || !solved);
                            compiled = checked.compiled;
                            said += &(checked.stdout + &checked.stderr);
                        }
                        (good != solved || compiled == (e.broken && !solved)).then(|| format!("{id} / {} (solved: {solved})\n{said}", e.title))
                    });
                }
            }
        }
        no_problems(jobs).await;
    }
}
