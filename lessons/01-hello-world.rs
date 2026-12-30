//! title: Hello, world
//! stage: Basics
//! react: `main` is like the call that mounts your `<App />`. It's where everything starts.
//! try: Change the message and press Run.
//! try: Remove one closing quote and read the error. Rust's errors tell you where and why.
//!
//! Every Rust program starts in a function called `main`. `println!` prints a line.
//! The `!` means it's a macro: code that writes code before your program is compiled.
//!
//! Rust is compiled. When you press Run, the real `rustc` compiler turns this into a
//! native program, then runs it.

fn main() {
    println!("Hello, world!");

    let name = "Rustic";
    println!("Welcome to {name}."); // variables go straight into the text
    println!("2 + 2 = {}", 2 + 2); // anything longer goes after a comma
}
