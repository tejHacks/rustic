//! title: Testing
//! stage: Going deeper
//! react: Jest or Vitest with nothing to install. Tests can sit right beside the code.
//! try: Press Run tests, then break `slugify` on purpose and run them again.
//! try: Add a test for text that is only symbols.
//!
//! Mark a function with `#[test]` and `cargo test` finds it. `assert_eq!` compares two values
//! and shows both when they differ.
//!
//! `#[cfg(test)]` keeps the tests out of your real program. Every lesson in this course is
//! checked by a test that compiles and runs it.

/// Turns a title into something that fits in a web address.
fn slugify(title: &str) -> String {
    title
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn main() {
    println!("{}", slugify("Hello, Rust World!"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_words() {
        assert_eq!(slugify("Hello, Rust World!"), "hello-rust-world");
    }

    #[test]
    fn ignores_extra_symbols() {
        assert_eq!(slugify("  --A   b-- "), "a-b");
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn going_past_the_end_panics() {
        let empty: Vec<i32> = vec![];
        let _ = empty[0];
    }
}
