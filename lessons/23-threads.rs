//! title: Threads and channels
//! stage: Advanced
//! react: Web Workers with `postMessage`, but typed, and as easy as calling a function.
//! try: Remove `drop(sender)` and see why the loop never ends. Rustic stops it after 5 seconds.
//! try: Delete the first `move` and read the error.
//!
//! `thread::spawn` runs a closure at the same time as the rest of your program. A channel
//! sends values from one thread to another, and sending moves ownership, so two threads never
//! touch the same thing.
//!
//! `thread::scope` goes further: its threads can borrow from the function, because they
//! always finish before it does.

use std::sync::mpsc;
use std::thread;

fn main() {
    let (sender, receiver) = mpsc::channel();
    for id in 1..=3 {
        let sender = sender.clone();
        thread::spawn(move || {
            let answer: u64 = (1..=id * 1000).sum();
            sender.send((id, answer)).unwrap();
        });
    }
    drop(sender); // the loop below ends when every sender is gone

    let mut results: Vec<_> = receiver.iter().collect(); // arrives in any order
    results.sort();
    println!("{results:?}");

    let numbers: Vec<u64> = (1..=1_000_000).collect();
    let total: u64 = thread::scope(|scope| {
        let jobs: Vec<_> = numbers
            .chunks(250_000)
            .map(|part| scope.spawn(move || part.iter().sum::<u64>())) // borrows, no copying
            .collect();
        jobs.into_iter().map(|job| job.join().unwrap()).sum()
    });
    println!("Four threads added up to {total}");
}
