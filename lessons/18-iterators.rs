//! title: Iterators
//! stage: Going deeper
//! react: `.map().filter()` like JSX lists, but lazy: no arrays are built in between, and nothing happens until you collect.
//! try: Add `.inspect(|n| println!("saw {n}"))` after `(1..)` to watch how lazy it is.
//! try: Take the first 12 Fibonacci numbers and add them up.
//!
//! An iterator hands out one item at a time. You build a chain of steps, then something like
//! `collect`, `sum` or `for` pulls items through it.
//!
//! The compiler turns the chain into a tight loop, so it's as fast as writing the loop
//! yourself. Give your own type a `next` method and it gets all of these for free.

struct Fibonacci { now: u64, next: u64 }

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let value = self.now;
        self.now = self.next;
        self.next += value;
        Some(value)
    }
}

fn main() {
    // An endless range is fine, because only what's needed gets made.
    let squares: Vec<u32> = (1..).map(|n| n * n).filter(|n| n % 2 == 1).take(5).collect();
    println!("{squares:?}");

    let even_sum: u64 = Fibonacci { now: 0, next: 1 }
        .take_while(|n| *n < 4_000_000)
        .filter(|n| n % 2 == 0)
        .sum();
    println!("Even Fibonacci numbers under 4 million add up to {even_sum}");

    let names = ["Ada", "Ben", "Chi"];
    let ages = [36, 28, 41];
    for (i, (name, age)) in names.iter().zip(ages).enumerate() {
        println!("{}. {name} is {age}", i + 1);
    }

    // Collecting results stops at the first error.
    let good: Result<Vec<i32>, _> = "1 2 3".split(' ').map(str::parse::<i32>).collect();
    let bad: Result<Vec<i32>, _> = "1 two 3".split(' ').map(str::parse::<i32>).collect();
    println!("{good:?} {}", bad.is_err());
}
