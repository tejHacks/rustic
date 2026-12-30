//! title: If, loops and ranges
//! stage: Basics
//! react: `if` gives back a value, so it does the job of `condition ? a : b` in JSX. `for` does the job of `.map` over a list.
//! try: Change the range to `1..=20`.
//! try: Print the numbers in reverse with `(1..=15).rev()`.
//!
//! `1..5` stops before 5. `1..=5` includes it.
//!
//! There are three loops: `for` goes through things, `while` runs as long as something is
//! true, and `loop` runs until you `break`. A `loop` can hand back a value when it breaks.

fn main() {
    for n in 1..=15 {
        let word = if n % 15 == 0 {
            "FizzBuzz".to_string()
        } else if n % 5 == 0 {
            "Buzz".to_string()
        } else if n % 3 == 0 {
            "Fizz".to_string()
        } else {
            n.to_string()
        };
        print!("{word} ");
    }
    println!();

    let mut power = 1;
    let answer = loop {
        power *= 2;
        if power > 1000 {
            break power;
        }
    };
    println!("First power of two over 1000: {answer}");
}
