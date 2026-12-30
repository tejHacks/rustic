//! title: Types
//! stage: Basics
//! react: Like TypeScript, but the types are real. They decide how much memory is used and still exist when the program runs.
//! try: Set `small` to 256 and run it.
//! try: Add `whole + price` without `as f64`. Rust never converts numbers silently.
//!
//! The compiler usually works types out for you. The common ones are `i32` (whole
//! numbers), `f64` (decimals), `bool`, `char` and `&str` (text).
//!
//! The number in the name is its size in bits. `u8` has no sign and holds 0 to 255.

fn main() {
    let whole: i32 = -7;
    let price: f64 = 19.99;
    let small: u8 = 255;
    let ready = true; // bool, worked out by the compiler
    let letter = 'ñ'; // char holds any Unicode character

    println!("{whole} {price} {small} {ready} {letter}");
    println!("Mixed: {:.2}", whole as f64 + price);

    // A tuple groups different types. An array holds a fixed number of one type.
    let point = (3, 4.5);
    let days = ["Mon", "Tue", "Wed"];
    println!("{} and {}, {} days, first is {}", point.0, point.1, days.len(), days[0]);

    // What happens past the maximum is your choice, never an accident.
    println!("{:?} {}", small.checked_add(1), small.saturating_add(1));
}
