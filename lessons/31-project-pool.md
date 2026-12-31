# Project: A thread pool
stage: Doing things at once
learn: Build a real tool with threads, channels and locks
learn: Shut threads down cleanly
learn: Keep working when one job fails

Starting a thread for every job is wasteful, and ten thousand at once would sink your computer. Real servers use a pool: a few workers that wait for jobs and take the next one whenever they're free. You'll build one. The Rustic server that runs on your computer uses Tokio's, and yours works on the same idea.

## The design

```text
run(job) ──► channel ──► Arc<Mutex<Receiver>>
                            │      │      │
                         worker worker worker
```

- A job is a closure. Different closures are different types, so to put them in one channel you box them: `Box<dyn FnOnce() + Send>`. Read it as "any closure that can be called once and sent to a thread". The lesson on trait objects explains `dyn`.
- A channel has only one receiving end, so the workers share it behind an `Arc<Mutex<...>>`.
- When the pool is dropped, it drops the sender. The channel closes, each worker's `recv` gives an error, and the workers stop. Then the pool joins them all.

`Drop` is a trait whose `drop` method runs when a value is cleaned up:

```rust
struct Door;

impl Drop for Door {
    fn drop(&mut self) {
        println!("the door closes");
    }
}

fn main() {
    let _door = Door;
    println!("inside the room");
}
```
```output
inside the room
the door closes
```

## A trap to avoid

`while let Ok(job) = receiver.lock().unwrap().recv() { job(); }` looks right, but it holds the lock while the job runs. Only one worker would ever work. Take the job out on its own line first, so the lock opens before you run it.

> Jobs may panic. One bad job shouldn't take a worker with it. `std::panic::catch_unwind(AssertUnwindSafe(job))` runs a closure and gives an `Err` if it panicked.

? Why is the sender an `Option<Sender<Job>>`?
= `drop` only gets `&mut self`, so it can't move the sender out of the struct. `Option::take` swaps in `None` and gives you the sender to drop.

# Exercise: Build the pool

Write `new`, `run`, and the `Drop`. Then `map` uses the pool to work on a whole list and returns the results in the original order.

hint: A worker's loop: `loop { let next = receiver.lock().unwrap().recv(); let Ok(job) = next else { break }; let _ = catch_unwind(AssertUnwindSafe(job)); }`
hint: In `drop`: `drop(self.sender.take());` first, then `for worker in self.workers.drain(..) { let _ = worker.join(); }`
hint: `map`: make a channel for the results. For each `(i, item)` run a job that sends `(i, work(item))`. Share `work` with an `Arc`. Drop your own sender, collect, sort by `i`, and keep the values.

```start
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send>;

struct Pool {
    sender: Option<Sender<Job>>,
    workers: Vec<JoinHandle<()>>,
}

impl Pool {
    fn new(size: usize) -> Pool {
        todo!()
    }

    /// Hands a job to the next free worker.
    fn run(&self, job: impl FnOnce() + Send + 'static) {
        todo!()
    }

    /// Does `work` on every item, and returns the results in the same order.
    fn map<T, R>(&self, items: Vec<T>, work: impl Fn(T) -> R + Send + Sync + 'static) -> Vec<R>
    where
        T: Send + 'static,
        R: Send + 'static,
    {
        todo!()
    }
}

/// Lets the workers finish what's waiting, then stops them.
impl Drop for Pool {
    fn drop(&mut self) {
        todo!()
    }
}

/// Runs `jobs` jobs and says how many were done by the time the pool is gone.
fn count_done(size: usize, jobs: u32) -> u32 {
    let done = Arc::new(Mutex::new(0));
    let pool = Pool::new(size);
    for _ in 0..jobs {
        let done = Arc::clone(&done);
        pool.run(move || *done.lock().unwrap() += 1);
    }
    drop(pool);
    *done.lock().unwrap()
}

fn main() {
    println!("{}", count_done(3, 100));
    let pool = Pool::new(4);
    println!("{:?}", pool.map(vec![1, 2, 3, 4], |n| n * n));
}
```
```solution
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send>;

struct Pool {
    sender: Option<Sender<Job>>,
    workers: Vec<JoinHandle<()>>,
}

impl Pool {
    fn new(size: usize) -> Pool {
        let (sender, receiver) = channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size)
            .map(|_| {
                let receiver = Arc::clone(&receiver);
                thread::spawn(move || {
                    loop {
                        let next = receiver.lock().unwrap().recv(); // the lock opens here
                        let Ok(job) = next else { break };
                        let _ = catch_unwind(AssertUnwindSafe(job));
                    }
                })
            })
            .collect();
        Pool { sender: Some(sender), workers }
    }

    /// Hands a job to the next free worker.
    fn run(&self, job: impl FnOnce() + Send + 'static) {
        if let Some(sender) = &self.sender {
            sender.send(Box::new(job)).expect("the workers live as long as the pool");
        }
    }

    /// Does `work` on every item, and returns the results in the same order.
    fn map<T, R>(&self, items: Vec<T>, work: impl Fn(T) -> R + Send + Sync + 'static) -> Vec<R>
    where
        T: Send + 'static,
        R: Send + 'static,
    {
        let work = Arc::new(work);
        let (sender, receiver) = channel();
        for (i, item) in items.into_iter().enumerate() {
            let (work, sender) = (Arc::clone(&work), sender.clone());
            self.run(move || {
                let _ = sender.send((i, work(item)));
            });
        }
        drop(sender);
        let mut results: Vec<(usize, R)> = receiver.iter().collect();
        results.sort_by_key(|(i, _)| *i);
        results.into_iter().map(|(_, result)| result).collect()
    }
}

/// Lets the workers finish what's waiting, then stops them.
impl Drop for Pool {
    fn drop(&mut self) {
        drop(self.sender.take());
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

/// Runs `jobs` jobs and says how many were done by the time the pool is gone.
fn count_done(size: usize, jobs: u32) -> u32 {
    let done = Arc::new(Mutex::new(0));
    let pool = Pool::new(size);
    for _ in 0..jobs {
        let done = Arc::clone(&done);
        pool.run(move || *done.lock().unwrap() += 1);
    }
    drop(pool);
    *done.lock().unwrap()
}

fn main() {
    println!("{}", count_done(3, 100));
    let pool = Pool::new(4);
    println!("{:?}", pool.map(vec![1, 2, 3, 4], |n| n * n));
}
```
```check
starts the right number of workers: Pool::new(3).workers.len() => 3
one worker does every job: count_done(1, 50) => 50
several workers finish before the pool is gone: count_done(4, 200) => 200
workers really work at the same time: { let p = Pool::new(2); let (a, b) = (Arc::new(std::sync::Barrier::new(2)), channel()); for _ in 0..2 { let (x, s) = (Arc::clone(&a), b.0.clone()); p.run(move || { x.wait(); s.send(1).unwrap(); }); } let got = (0..2).filter(|_| b.1.recv_timeout(std::time::Duration::from_secs(2)).is_ok()).count(); if got < 2 { std::mem::forget(p); } got } => 2
map keeps the order: Pool::new(4).map((1..=50).collect(), |n: i32| n * 2) => (1..=50).map(|n| n * 2).collect::<Vec<i32>>()
map can change the type: Pool::new(2).map(vec!["a", "bcd"], |t| t.len()) => vec![1, 3]
survives a job that panics: { let p = Pool::new(1); p.run(|| panic!("bad job")); p.map(vec![1], |n: i32| n + 1) } => vec![2]
```
