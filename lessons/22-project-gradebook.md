# Project: Gradebook
stage: Reusable code
learn: Read a whole file of data and find the bad lines
learn: Answer questions about it with iterators
learn: Put traits, closures and generics to work together

A teacher has a spreadsheet, saved as text. Each line is a student, a subject and a score:

```text
Ada,Maths,82
Ada,English,74
Bayo,Maths,45
```

You'll read it, report problems with their line numbers, and answer the teacher's questions: averages, rankings, and who needs help.

## The design

```text
text ──parse_all──► Vec<Mark> ──► average, ranking, report
         │
         └─ first bad line: Err("line 3: ...")
```

- `Mark::parse` reads one line.
- `parse_all` reads them all, skips empty lines, and puts the line number on any error.
- `average` takes a closure that chooses which marks count. One function then answers many questions: one student, one subject, or everything.

```rust
fn main() {
    // The trick behind `average`: let the caller decide what counts.
    let marks = [("Ada", 82), ("Bayo", 45), ("Ada", 74)];
    let count_where = |wanted: &str| marks.iter().filter(|m| m.0 == wanted).count();
    println!("{} {}", count_where("Ada"), count_where("Bayo"));
}
```
```output
2 1
```

## The errors

- `"line 2: expected name,subject,score"` when there aren't exactly three parts
- `"line 2: bad score: abc"` when the score isn't a number
- `"line 2: score over 100"`

> Real files have empty lines and stray spaces. Trim every part.

? Why does `average` return an `Option<f64>`?
= The closure might not choose any marks, and then there is no average.

# Exercise: Build the gradebook

`Mark::parse` gives errors without a line number. `parse_all` adds it.

hint: `let parts: Vec<&str> = line.split(',').map(|p| p.trim()).collect();` then `let [student, subject, score] = parts[..] else { return Err(...) };`
hint: In `parse_all`: `text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()).map(|(i, l)| Mark::parse(l).map_err(|e| format!("line {}: {e}", i + 1))).collect()`
hint: For the ranking, get the students' names without repeats, pair each with their average, then sort. Decimals can't be sorted with `sort_by_key`. Use `list.sort_by(|a, b| b.1.total_cmp(&a.1))` for high to low.
hint: For `Display`: `write!(f, "{} got {} in {}", ...)`.

```start
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
struct Mark {
    student: String,
    subject: String,
    score: u32,
}

impl Mark {
    /// Reads one line, such as `Ada,Maths,82`.
    fn parse(line: &str) -> Result<Mark, String> {
        todo!()
    }
}

/// Prints like this: Ada got 82 in Maths
impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

/// Reads every line, or says which one is wrong.
fn parse_all(text: &str) -> Result<Vec<Mark>, String> {
    todo!()
}

/// The average score of the marks that `wanted` chooses.
fn average(marks: &[Mark], wanted: impl Fn(&Mark) -> bool) -> Option<f64> {
    todo!()
}

/// Every student with their average, the best first.
fn ranking(marks: &[Mark]) -> Vec<(String, f64)> {
    todo!()
}

const FILE: &str = "
Ada, Maths, 82
Ada, English, 74
Bayo, Maths, 45

Bayo, English, 61
Chi, Maths, 90
";

fn main() {
    let marks = match parse_all(FILE) {
        Ok(marks) => marks,
        Err(problem) => return println!("{problem}"),
    };
    println!("{}", marks[0]);
    println!("Maths: {:?}", average(&marks, |m| m.subject == "Maths"));
    for (student, average) in ranking(&marks) {
        println!("{student:<6}{average:.1}");
    }
    println!("{:?}", parse_all("Ada,Maths,82\nBayo,Maths"));
}
```
```solution
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
struct Mark {
    student: String,
    subject: String,
    score: u32,
}

impl Mark {
    /// Reads one line, such as `Ada,Maths,82`.
    fn parse(line: &str) -> Result<Mark, String> {
        let parts: Vec<&str> = line.split(',').map(|p| p.trim()).collect();
        let [student, subject, score] = parts[..] else {
            return Err("expected name,subject,score".to_string());
        };
        let score = score.parse().map_err(|_| format!("bad score: {score}"))?;
        if score > 100 {
            return Err("score over 100".to_string());
        }
        Ok(Mark { student: student.to_string(), subject: subject.to_string(), score })
    }
}

/// Prints like this: Ada got 82 in Maths
impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} got {} in {}", self.student, self.score, self.subject)
    }
}

/// Reads every line, or says which one is wrong.
fn parse_all(text: &str) -> Result<Vec<Mark>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(i, line)| Mark::parse(line).map_err(|e| format!("line {}: {e}", i + 1)))
        .collect()
}

/// The average score of the marks that `wanted` chooses.
fn average(marks: &[Mark], wanted: impl Fn(&Mark) -> bool) -> Option<f64> {
    let scores: Vec<u32> = marks.iter().filter(|m| wanted(m)).map(|m| m.score).collect();
    if scores.is_empty() {
        return None;
    }
    Some(scores.iter().sum::<u32>() as f64 / scores.len() as f64)
}

/// Every student with their average, the best first.
fn ranking(marks: &[Mark]) -> Vec<(String, f64)> {
    let mut students: Vec<&str> = marks.iter().map(|m| m.student.as_str()).collect();
    students.sort();
    students.dedup(); // removes neighbours that are the same
    let mut list: Vec<(String, f64)> = students
        .into_iter()
        .filter_map(|name| Some((name.to_string(), average(marks, |m| m.student == name)?)))
        .collect();
    list.sort_by(|a, b| b.1.total_cmp(&a.1));
    list
}

const FILE: &str = "
Ada, Maths, 82
Ada, English, 74
Bayo, Maths, 45

Bayo, English, 61
Chi, Maths, 90
";

fn main() {
    let marks = match parse_all(FILE) {
        Ok(marks) => marks,
        Err(problem) => return println!("{problem}"),
    };
    println!("{}", marks[0]);
    println!("Maths: {:?}", average(&marks, |m| m.subject == "Maths"));
    for (student, average) in ranking(&marks) {
        println!("{student:<6}{average:.1}");
    }
    println!("{:?}", parse_all("Ada,Maths,82\nBayo,Maths"));
}
```
```check
reads one line: Mark::parse("Ada, Maths, 82") => Ok(Mark { student: "Ada".to_string(), subject: "Maths".to_string(), score: 82 })
too few parts: Mark::parse("Ada,Maths") => Err("expected name,subject,score".to_string())
a bad score: Mark::parse("Ada,Maths,abc") => Err("bad score: abc".to_string())
a score over 100: Mark::parse("Ada,Maths,101") => Err("score over 100".to_string())
prints a mark: Mark { student: "Ada".to_string(), subject: "Maths".to_string(), score: 82 }.to_string() => "Ada got 82 in Maths"
reads the file and skips empty lines: parse_all(FILE).unwrap().len() => 5
says which line is wrong: parse_all("Ada,Maths,82\n\nBayo,Maths") => Err("line 3: expected name,subject,score".to_string())
average of one student: average(&parse_all(FILE).unwrap(), |m| m.student == "Ada") => Some(78.0)
average of nobody: average(&parse_all(FILE).unwrap(), |m| m.student == "Zed") => None
ranks the best first: ranking(&parse_all(FILE).unwrap()) => vec![("Chi".to_string(), 90.0), ("Ada".to_string(), 78.0), ("Bayo".to_string(), 53.0)]
```
