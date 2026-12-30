//! title: Closures
//! stage: Going deeper
//! react: Arrow functions, written `|x| x + 1`. No stale closures: Rust checks what each one borrows, changes or takes.
//! try: Remove `move` in `multiplier` and read why it's needed.
//! try: Write `compose(f, g)` that returns `move |x| g(f(x))`.
//!
//! A closure is a function that can use variables around it. How it uses them decides its
//! kind: `Fn` only reads, `FnMut` changes them, `FnOnce` uses them up and can run once.
//!
//! `move` makes the closure own what it uses. You need it when the closure outlives the
//! place it was made, such as in a new thread.

fn multiplier(by: i32) -> impl Fn(i32) -> i32 {
    move |n| n * by
}

fn repeat(times: u32, mut action: impl FnMut(u32)) {
    for i in 1..=times {
        action(i);
    }
}

fn main() {
    let triple = multiplier(3);
    println!("{}", triple(14));

    let mut log = Vec::new();
    repeat(3, |i| log.push(format!("click {i}"))); // changes `log`
    println!("{log:?}");

    let gift = String::from("a book");
    let open = move || gift; // gives `gift` away, so it can run only once
    println!("You got {}", open());

    let steps: Vec<(&str, Box<dyn Fn(f64) -> f64>)> =
        vec![("half", Box::new(|x| x / 2.0)), ("square", Box::new(|x| x * x)), ("root", Box::new(f64::sqrt))];
    for (name, step) in &steps {
        println!("{name}: {}", step(16.0));
    }
}
