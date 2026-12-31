# Sharing between threads
stage: Doing things at once
learn: Share a value between threads with `Arc`
learn: Change it safely with `Mutex` and `RwLock`
learn: Count quickly with atomics
react: Like a store that several workers write to, where the lock makes them take turns.

Messages are one way for threads to work together. The other is sharing one value that all of them can reach. You know the single-thread version already: `Rc<RefCell<T>>`. For threads, each half has a stronger twin.

```text
one thread      many threads
Rc       ───►   Arc      several owners, counted safely
RefCell  ───►   Mutex    one at a time may change it
```

## Mutex: take turns

A mutex is like a toilet with one key. You take the key with `lock()`, do what you need, and give it back. Others wait outside. The value is inside the mutex, so you can't reach it without the key.

```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let total = Mutex::new(0);
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..1000 {
                    *total.lock().unwrap() += 1;
                } // the lock is given back at the end of each line
            });
        }
    });
    println!("{}", total.lock().unwrap());
}
```
```output
4000
```

`lock()` returns a guard. While the guard exists, you hold the lock. When it goes out of scope, the lock opens. There's no `unlock` to forget. (The `unwrap` is there because `lock` gives an error if another thread panicked while holding it.)

Without the lock, two threads could both read 5, both add 1, and both write 6. One count would be lost. In Rust, that version doesn't compile.

## Arc: when threads aren't scoped

A plain `thread::spawn` can't borrow, so each thread needs to own a handle. `Rc` isn't safe for that, and the compiler says so:

```rust fails
use std::rc::Rc;
use std::thread;

fn main() {
    let name = Rc::new(String::from("Ada"));
    let copy = Rc::clone(&name);
    thread::spawn(move || println!("{copy}")).join().unwrap();
}
```
```output
error[E0277]: `Rc<String>` cannot be sent between threads safely
```

`Arc` is the safe version. The A stands for atomic, which means its counter can't be disturbed halfway.

```rust
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let votes = Arc::new(Mutex::new(HashMap::new()));
    let mut workers = Vec::new();
    for choice in ["tea", "coffee", "tea"] {
        let votes = Arc::clone(&votes);
        workers.push(thread::spawn(move || {
            *votes.lock().unwrap().entry(choice).or_insert(0) += 1;
        }));
    }
    for worker in workers {
        worker.join().unwrap();
    }
    println!("tea: {}", votes.lock().unwrap()["tea"]);
}
```
```output
tea: 2
```

How does Rust know? Two traits, `Send` and `Sync`, mark the types that are safe to send to a thread or share with one. `Rc` has neither. You almost never write them yourself.

## RwLock and atomics

- `RwLock` lets many read at the same time, or one write. Good when you read often and rarely change anything.
- Atomics, such as `AtomicU32`, are numbers that threads can change without a lock. Good for counters.

```rust
use std::sync::RwLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

fn main() {
    let rate = RwLock::new(1500);
    let visits = AtomicU32::new(0);
    thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| {
                let _now = *rate.read().unwrap(); // all three can read together
                visits.fetch_add(1, Ordering::Relaxed);
            });
        }
    });
    *rate.write().unwrap() = 1600;
    println!("{} {}", visits.load(Ordering::Relaxed), rate.read().unwrap());
}
```
```output
3 1600
```

`Ordering` says how strictly other memory must stay in step. `Relaxed` is right for plain counters.

> **Common mistakes.** Holding a lock while doing something slow, so everyone waits. Taking two locks in a different order in two places: each thread can end up waiting for the other for ever. That's a deadlock, and Rust doesn't prevent it. Always lock in the same order.

? When is a mutex unlocked?
= When its guard goes out of scope, or when you `drop` it.

? Which would you use for a page view counter that many threads add to?
= An atomic, such as `AtomicU32`. It's just a number, so no lock is needed.

# Exercise: A bank that adds up

`transfer` moves money between two accounts in one shared list. It must check and move in one go, under one lock. If it checked first, let go, and then locked again, another thread could spend the money in between.

Return `false` if there isn't enough.

hint: Lock once and keep the guard: `let mut accounts = accounts.lock().unwrap();`
hint: Then use it like a normal `Vec`: `if accounts[from] < amount { return false; }`

```start
use std::sync::Mutex;
use std::thread;

fn transfer(accounts: &Mutex<Vec<u32>>, from: usize, to: usize, amount: u32) -> bool {
    todo!()
}

/// Many threads move money around at once. The total must stay the same.
fn busy_day(accounts: &Mutex<Vec<u32>>) {
    thread::scope(|scope| {
        for t in 0..4 {
            scope.spawn(move || {
                for i in 0..500 {
                    transfer(accounts, (t + i) % 3, (t + i + 1) % 3, 7);
                }
            });
        }
    });
}

fn main() {
    let accounts = Mutex::new(vec![1000, 1000, 1000]);
    println!("{}", transfer(&accounts, 0, 1, 300));
    busy_day(&accounts);
    println!("{}", accounts.lock().unwrap().iter().sum::<u32>());
}
```
```solution
use std::sync::Mutex;
use std::thread;

fn transfer(accounts: &Mutex<Vec<u32>>, from: usize, to: usize, amount: u32) -> bool {
    let mut accounts = accounts.lock().unwrap();
    if accounts[from] < amount {
        return false;
    }
    accounts[from] -= amount;
    accounts[to] += amount;
    true
}

/// Many threads move money around at once. The total must stay the same.
fn busy_day(accounts: &Mutex<Vec<u32>>) {
    thread::scope(|scope| {
        for t in 0..4 {
            scope.spawn(move || {
                for i in 0..500 {
                    transfer(accounts, (t + i) % 3, (t + i + 1) % 3, 7);
                }
            });
        }
    });
}

fn main() {
    let accounts = Mutex::new(vec![1000, 1000, 1000]);
    println!("{}", transfer(&accounts, 0, 1, 300));
    busy_day(&accounts);
    println!("{}", accounts.lock().unwrap().iter().sum::<u32>());
}
```
```check
moves the money: { let a = Mutex::new(vec![100, 0]); let ok = transfer(&a, 0, 1, 40); (ok, a.into_inner().unwrap()) } => (true, vec![60, 40])
refuses when there isn't enough: { let a = Mutex::new(vec![10, 0]); let ok = transfer(&a, 0, 1, 40); (ok, a.into_inner().unwrap()) } => (false, vec![10, 0])
no money is lost on a busy day: { let a = Mutex::new(vec![1000, 1000, 1000]); busy_day(&a); a.into_inner().unwrap().iter().sum::<u32>() } => 3000
```

# Exercise: Count visitors from every thread

Finish `Counter`. Cloning it must give another handle to the same count, so any thread can have one. Use an `AtomicU32` inside an `Arc`.

hint: `self.count.fetch_add(1, Ordering::Relaxed);` works with `&self`. No lock and no `mut`.
hint: `self.count.load(Ordering::Relaxed)` reads it. `#[derive(Clone)]` clones the `Arc`, which is what you want.

```start
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

#[derive(Clone, Default)]
struct Counter {
    count: Arc<AtomicU32>,
}

impl Counter {
    fn visit(&self) {
        todo!()
    }

    fn total(&self) -> u32 {
        todo!()
    }
}

fn open_doors(counter: &Counter, doors: u32, people: u32) {
    let workers: Vec<_> = (0..doors)
        .map(|_| {
            let counter = counter.clone();
            thread::spawn(move || (0..people).for_each(|_| counter.visit()))
        })
        .collect();
    workers.into_iter().for_each(|w| w.join().unwrap());
}

fn main() {
    let counter = Counter::default();
    open_doors(&counter, 4, 250);
    println!("{}", counter.total());
    println!("{:?}", AtomicU32::new(1).load(Ordering::Relaxed));
}
```
```solution
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

#[derive(Clone, Default)]
struct Counter {
    count: Arc<AtomicU32>,
}

impl Counter {
    fn visit(&self) {
        self.count.fetch_add(1, Ordering::Relaxed);
    }

    fn total(&self) -> u32 {
        self.count.load(Ordering::Relaxed)
    }
}

fn open_doors(counter: &Counter, doors: u32, people: u32) {
    let workers: Vec<_> = (0..doors)
        .map(|_| {
            let counter = counter.clone();
            thread::spawn(move || (0..people).for_each(|_| counter.visit()))
        })
        .collect();
    workers.into_iter().for_each(|w| w.join().unwrap());
}

fn main() {
    let counter = Counter::default();
    open_doors(&counter, 4, 250);
    println!("{}", counter.total());
    println!("{:?}", AtomicU32::new(1).load(Ordering::Relaxed));
}
```
```check
starts at zero: Counter::default().total() => 0
counts one: { let c = Counter::default(); c.visit(); c.total() } => 1
clones share the count: { let c = Counter::default(); c.clone().visit(); c.total() } => 1
counts every thread: { let c = Counter::default(); open_doors(&c, 8, 500); c.total() } => 4000
```

# Exercise: Word count on many threads

Count words over several texts, one thread per text, into one shared map. To avoid threads waiting for each other all the time, let each thread first count into its own small map, and only lock the shared one to add its results.

hint: In each thread: make a local `HashMap`, count with `entry`, then `let mut all = all.lock().unwrap();` and add each local count to it.
hint: After the scope, `all.into_inner().unwrap()` takes the map out of the mutex.

```start
use std::collections::HashMap;
use std::sync::Mutex;
use std::thread;

fn count_all(texts: &[&str]) -> HashMap<String, u32> {
    let all: Mutex<HashMap<String, u32>> = Mutex::new(HashMap::new());
    thread::scope(|scope| {
        todo!()
    });
    all.into_inner().unwrap()
}

fn main() {
    let counts = count_all(&["to be or not to be", "to do"]);
    println!("{}", counts["to"]);
}
```
```solution
use std::collections::HashMap;
use std::sync::Mutex;
use std::thread;

fn count_all(texts: &[&str]) -> HashMap<String, u32> {
    let all: Mutex<HashMap<String, u32>> = Mutex::new(HashMap::new());
    thread::scope(|scope| {
        for text in texts {
            scope.spawn(|| {
                let mut mine: HashMap<&str, u32> = HashMap::new();
                for word in text.split_whitespace() {
                    *mine.entry(word).or_insert(0) += 1;
                }
                let mut all = all.lock().unwrap();
                for (word, count) in mine {
                    *all.entry(word.to_string()).or_insert(0) += count;
                }
            });
        }
    });
    all.into_inner().unwrap()
}

fn main() {
    let counts = count_all(&["to be or not to be", "to do"]);
    println!("{}", counts["to"]);
}
```
```check
adds across texts: count_all(&["to be or not to be", "to do"])["to"] => 3
counts within one: count_all(&["a a a"])["a"] => 3
knows the different words: count_all(&["a b", "b c", "c d"]).len() => 4
no texts: count_all(&[]).len() => 0
```
