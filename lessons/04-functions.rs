//! title: Functions
//! stage: Basics
//! react: A component takes typed props and returns something. So does every Rust function.
//! try: Put a semicolon after `width * height` and run it. Why does Rust complain?
//! try: Write a function `is_even(n: i32) -> bool` and call it.
//!
//! Every parameter needs a type, and `->` gives the type that comes back.
//!
//! The last line, without a semicolon, is the return value. In Rust almost everything
//! is an expression that produces a value, including blocks in braces.

fn area(width: f64, height: f64) -> f64 {
    width * height // no semicolon: this is what we return
}

fn describe(size: f64) -> &'static str {
    if size > 50.0 {
        return "large"; // `return` is for leaving early
    }
    "small"
}

fn main() {
    let room = area(6.0, 9.5);
    println!("{room} square metres is {}", describe(room));

    let total = {
        let tax = 0.075;
        100.0 * (1.0 + tax)
    }; // a block has a value too
    println!("With tax: {total}");
}
