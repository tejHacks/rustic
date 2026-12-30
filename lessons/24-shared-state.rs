//! title: Shared state with Arc and Mutex
//! stage: Advanced
//! react: Many workers updating one store, with the race conditions ruled out by the compiler.
//! try: Swap `Arc` for `Rc`. The error is Rust stopping a data race before it exists.
//! try: Start 8 threads instead of 4 and check that the totals stay exact.
//!
//! `Arc` is an `Rc` that threads can share. `Mutex` lets one thread in at a time. You can't
//! reach the data without locking it, and it unlocks itself when the guard goes away.
//!
//! Two marker traits keep this honest. `Send` means a value can move to another thread, and
//! `Sync` means it can be shared. For a simple counter, an atomic is faster than a lock.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let votes = Arc::new(Mutex::new(HashMap::new()));
    let visits = Arc::new(AtomicU64::new(0));

    let workers: Vec<_> = (0..4)
        .map(|id| {
            let (votes, visits) = (Arc::clone(&votes), Arc::clone(&visits));
            thread::spawn(move || {
                for n in 0..1000 {
                    visits.fetch_add(1, Ordering::Relaxed);
                    let choice = if (n + id) % 3 == 0 { "tabs" } else { "spaces" };
                    *votes.lock().unwrap().entry(choice).or_insert(0) += 1;
                } // the lock is released after every vote
            })
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }

    let votes = votes.lock().unwrap();
    let total: i32 = votes.values().sum();
    println!("{} visits, {total} votes", visits.load(Ordering::Relaxed));
    println!("spaces win: {}", votes["spaces"] > votes["tabs"]);
}
