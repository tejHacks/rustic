//! title: Strings and slices
//! stage: The heart of Rust
//! react: `String` is like state you own. `&str` is like reading a prop: a view into text that someone else owns.
//! try: Print `&text[0..1]` for the word "ñandú". Why does it crash?
//! try: Use `text.split_whitespace().rev()` to reverse the words.
//!
//! `String` owns its text and can grow. `&str` is a slice: a view of some text, wherever it
//! lives. Functions that only read should take `&str`, because it accepts both.
//!
//! Text is UTF-8, so one character can take several bytes. `.len()` counts bytes and
//! `.chars()` goes through characters.

fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

fn main() {
    let mut text = String::from("Rust is");
    text.push_str(" fast");
    text += "!";
    println!("{text} First word: {}", first_word(&text));

    let word = "ñandú";
    println!("{word}: {} bytes, {} characters", word.len(), word.chars().count());

    // Slices work on lists as well.
    let numbers = [10, 20, 30, 40, 50];
    println!("{:?} {:?}", &numbers[1..4], &numbers[3..]);

    let shout: String = word.chars().rev().flat_map(char::to_uppercase).collect();
    println!("{shout}");
}
