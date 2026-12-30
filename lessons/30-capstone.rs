//! title: Capstone: a tiny language
//! stage: Advanced
//! react: This is what Babel does to JSX: text to tokens, tokens to a result. In about 70 lines.
//! try: Add a `print` that works on several names: `print a b`.
//! try: Support brackets: in `atom`, match `(`, call `sum`, then expect `)`.
//! try: Now read `server/src/runner.rs`. You know everything it uses except Tokio.
//!
//! Here everything meets: enums, `match`, `Result` with `?`, iterators, borrowing with
//! lifetimes, and a `HashMap`. It reads a small program, understands which sums come first,
//! and runs it.
//!
//! When this makes sense, you can write Rust. Next, open the two projects: `life` runs in
//! your browser as WebAssembly, and `seek` searches files on every core.

use std::collections::HashMap;
use std::iter::Peekable;
use std::str::SplitWhitespace;

type Vars<'a> = HashMap<&'a str, f64>;

struct Parser<'a, 'v> {
    words: Peekable<SplitWhitespace<'a>>,
    vars: &'v Vars<'a>,
}

impl Parser<'_, '_> {
    /// sum = product (("+" | "-") product)*
    fn sum(&mut self) -> Result<f64, String> {
        let mut total = self.product()?;
        while let Some(sign) = self.words.next_if(|w| matches!(*w, "+" | "-")) {
            let next = self.product()?;
            total += if sign == "+" { next } else { -next };
        }
        Ok(total)
    }
    /// product = atom (("*" | "/") atom)*, so these bind tighter than + and -
    fn product(&mut self) -> Result<f64, String> {
        let mut total = self.atom()?;
        while let Some(sign) = self.words.next_if(|w| matches!(*w, "*" | "/")) {
            let next = self.atom()?;
            match (sign, next) {
                ("*", n) => total *= n,
                (_, 0.0) => return Err("can't divide by zero".into()),
                (_, n) => total /= n,
            }
        }
        Ok(total)
    }
    fn atom(&mut self) -> Result<f64, String> {
        let word = self.words.next().ok_or("something is missing at the end")?;
        word.parse().ok().or_else(|| self.vars.get(word).copied()).ok_or(format!("I don't know `{word}`"))
    }
}

fn evaluate<'a>(text: &'a str, vars: &Vars<'a>) -> Result<f64, String> {
    let mut parser = Parser { words: text.split_whitespace().peekable(), vars };
    let value = parser.sum()?;
    match parser.words.next() {
        Some(extra) => Err(format!("I didn't expect `{extra}`")),
        None => Ok(value),
    }
}

fn run(program: &str) -> Result<(), String> {
    let mut vars = Vars::new();
    for (i, line) in program.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let at = |e| format!("line {}: {e}", i + 1);
        if let Some(rest) = line.trim().strip_prefix("print ") {
            println!("{}", evaluate(rest, &vars).map_err(at)?);
        } else {
            let (name, value) = line.split_once('=').ok_or_else(|| at("expected name = value".into()))?;
            let value = evaluate(value, &vars).map_err(at)?;
            vars.insert(name.trim(), value);
        }
    }
    Ok(())
}

fn main() {
    let program = "
price = 1500
people = 4
total = price * people + 500
print total
print total / people - 1
print total / nobody";
    if let Err(problem) = run(program) {
        println!("Stopped at {problem}");
    }
}
