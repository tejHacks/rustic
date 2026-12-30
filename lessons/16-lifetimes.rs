//! title: Lifetimes
//! stage: Going deeper
//! react: Think of a stale ref to an unmounted element. Lifetimes let the compiler prove that a reference never outlives what it points to.
//! try: Remove every `'a` from `longest` and read what the compiler asks.
//! try: Move `println!("{best}")` below the inner block's closing brace.
//!
//! Every reference has a lifetime: how long it stays valid. Usually the compiler works it out.
//!
//! When a function takes two references and returns one, it can't tell which one you'll give
//! back. `'a` answers that: the result is valid only while both inputs are. It doesn't make
//! anything live longer. It only describes what is already true.

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// A struct that borrows must say so. It can't outlive the text.
struct Highlight<'t> {
    part: &'t str,
}

impl<'t> Highlight<'t> {
    fn find(text: &'t str, word: &str) -> Option<Self> {
        let start = text.find(word)?;
        Some(Highlight { part: &text[start..start + word.len()] })
    }
}

fn main() {
    let outer = String::from("a long sentence");
    {
        let inner = String::from("short");
        let best = longest(&outer, &inner);
        println!("{best}");
    } // `inner` is gone here, so `best` must be too

    if let Some(found) = Highlight::find(&outer, "sentence") {
        println!("highlight: {}", found.part);
    }
}
