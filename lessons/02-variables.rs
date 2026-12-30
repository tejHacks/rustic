//! title: Variables that don't change
//! stage: Basics
//! react: `let` works like `const`, and state should never be changed in place. Rust makes that the default everywhere.
//! try: Delete the word `mut` and run it. The compiler shows you the fix.
//! try: Change `MAX_LIVES` to a negative number. Why does `u32` refuse?
//!
//! Variables can't be changed unless you say `mut`. So when you read someone's code,
//! you know at a glance what can move.
//!
//! You can also reuse a name with a second `let`. That's called shadowing: it makes a
//! new variable, which can even have a different type.

const MAX_LIVES: u32 = 3; // constants always need a type

fn main() {
    let player = "Tolu";
    let mut score = 0;
    score += 10;
    score += 5;
    println!("{player} has {score} points and {MAX_LIVES} lives");

    let input = "42"; // text
    let input: i32 = input.parse().unwrap(); // now a number
    println!("Next year: {}", input + 1);
}
