//! title: Borrowing
//! stage: The heart of Rust
//! react: `&T` is like props: read only. `&mut T` is like holding the only setter: while you have it, nobody else can read or write.
//! try: Move `let reader = &list;` above `add(&mut list, ...)` and keep the last print. The borrow checker stops you.
//! try: Write a function that takes `&mut Vec<String>` and clears it.
//!
//! Usually you want to use a value without owning it. `&` borrows it for reading and
//! `&mut` borrows it for changing.
//!
//! The rule: any number of readers, or exactly one writer, never both at once. That single
//! rule removes a whole family of bugs, including data races between threads.

fn total_letters(words: &[String]) -> usize {
    words.iter().map(|w| w.len()).sum()
}

fn add(words: &mut Vec<String>, word: &str) {
    words.push(word.to_string());
}

fn main() {
    let mut list = vec![String::from("faith"), String::from("hope")];
    println!("{} letters", total_letters(&list)); // lent, not given away

    add(&mut list, "love"); // one writer

    let reader = &list; // many readers
    let another = &list;
    println!("{reader:?} has {} words", another.len());
}
