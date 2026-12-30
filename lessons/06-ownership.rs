//! title: Ownership
//! stage: The heart of Rust
//! react: In JavaScript two variables can point at one object and surprise each other. In Rust each value has exactly one owner.
//! try: Remove the `//` before `println!("{first}")` and read the error.
//! try: Change `let second = first;` to `let second = first.clone();` and try again.
//!
//! This is the idea that makes Rust different. Every value has one owner. When the owner
//! goes out of scope, the value is cleaned up at once. No garbage collector, and no
//! forgetting to free memory.
//!
//! Giving a `String` to another variable or function moves it. The old name can't be used
//! any more. Small values such as numbers are simply copied.

fn eat(food: String) {
    println!("Eating {food}");
} // `food` is dropped here

fn main() {
    let first = String::from("jollof rice");
    let second = first; // ownership moves
    // println!("{first}");
    println!("second owns {second}");

    eat(second); // moved into the function, gone afterwards

    let a = 5;
    let b = a; // numbers are copied, so both still work
    println!("{a} {b}");
}
