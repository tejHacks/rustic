# Threads
stage: Doing things at once
learn: Run work at the same time with threads
learn: Get results back with `join` and channels
learn: Split a big job over several threads
react: Like Web Workers with `postMessage`, but typed, and as easy as calling a function.

Your computer has several cores, and each can work on something at the same time. A program normally uses one. A thread is a separate line of work that can run on another core.

In most languages, threads are famous for strange bugs that show up once a week. Rust's ownership rules catch the worst of them, called data races, before the program runs.

```rust
use std::thread;

fn main() {
    let worker = thread::spawn(|| {
        let sum: u64 = (1..=1000).sum();
        sum // the thread's result
    });

    println!("main carries on");
    let sum = worker.join().unwrap(); // wait for it, and take the result
    println!("the worker found {sum}");
}
```
```output
main carries on
the worker found 500500
```

`thread::spawn` starts a closure on a new thread and returns at once. `join` waits until it's done. If the thread panicked, `join` gives an `Err`, which is why there's an `unwrap`.

If `main` ends, all threads are cut off, finished or not. So always `join`.

## Moving data into a thread

A thread could outlive the function that started it. So it can't borrow local variables, because they might be gone:

```rust fails
use std::thread;

fn main() {
    let names = vec!["Ada", "Bayo"];
    let worker = thread::spawn(|| println!("{names:?}"));
    worker.join().unwrap();
}
```
```output
error[E0373]: closure may outlive the current function, but it borrows `names`, which is owned by the current function
```

Write `move`, and the closure takes ownership of what it uses.

```rust
use std::thread;

fn main() {
    let names = vec!["Ada", "Bayo"];
    let worker = thread::spawn(move || names.len()); // names lives there now
    println!("{}", worker.join().unwrap());
}
```
```output
2
```

## Borrowing with scoped threads

`thread::scope` promises that its threads finish before the scope ends. So they can borrow, with no `move` and no copies. This is the easiest way to split up a job:

```rust
use std::thread;

fn main() {
    let numbers: Vec<u64> = (1..=1_000_000).collect();

    let total: u64 = thread::scope(|scope| {
        let workers: Vec<_> = numbers
            .chunks(250_000) // four slices
            .map(|part| scope.spawn(move || part.iter().sum::<u64>()))
            .collect();
        workers.into_iter().map(|w| w.join().unwrap()).sum()
    });
    println!("{total}");
}
```
```output
500000500000
```

The `collect` in the middle matters. It starts all four threads first. Without it, iterators being lazy, you'd start one, wait for it, start the next, and gain nothing.

## Sending messages: channels

When threads have many results, send them through a channel as they come. It has a sending end and a receiving end. Clone the sender for each thread.

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (sender, receiver) = mpsc::channel();
    for id in 1..=3 {
        let sender = sender.clone();
        thread::spawn(move || {
            sender.send((id, id * 100)).unwrap();
        });
    }
    drop(sender); // the loop below ends when every sender is gone

    let mut results: Vec<(i32, i32)> = receiver.iter().collect();
    results.sort(); // they arrive in any order
    println!("{results:?}");
}
```
```output
[(1, 100), (2, 200), (3, 300)]
```

Sending moves the value, so two threads never hold the same thing.

> **Common mistakes.** Forgetting `drop(sender)`: the receiver then waits for ever, and your program never ends. Expecting threads to run in the order you started them. They don't. And using threads for tiny jobs, since starting one costs more than adding a few numbers.

? Three threads each print one line. In which order do the lines appear?
= You can't know. It can change every time you run it.

? Why does `thread::spawn` need `move`, but `scope.spawn` can borrow?
= A scope waits for its threads, so what they borrow is still there. A plain thread might live longer than the function that made it.

# Exercise: Two jobs at once

Work out the sum and the biggest number of a list at the same time, on two threads. Return both. The list is never empty.

hint: Use `thread::scope(|scope| { ... })` so both threads can borrow `numbers`.
hint: `let sum = scope.spawn(|| numbers.iter().sum::<i64>());` and the same for the biggest, then return `(sum.join().unwrap(), biggest.join().unwrap())`.

```start
use std::thread;

fn sum_and_biggest(numbers: &[i64]) -> (i64, i64) {
    todo!()
}

fn main() {
    println!("{:?}", sum_and_biggest(&[4, 9, 2]));
    println!("{}", thread::available_parallelism().is_ok());
}
```
```solution
use std::thread;

fn sum_and_biggest(numbers: &[i64]) -> (i64, i64) {
    thread::scope(|scope| {
        let sum = scope.spawn(|| numbers.iter().sum::<i64>());
        let biggest = scope.spawn(|| *numbers.iter().max().unwrap());
        (sum.join().unwrap(), biggest.join().unwrap())
    })
}

fn main() {
    println!("{:?}", sum_and_biggest(&[4, 9, 2]));
    println!("{}", thread::available_parallelism().is_ok());
}
```
```check
a small list: sum_and_biggest(&[4, 9, 2]) => (15, 9)
one number: sum_and_biggest(&[7]) => (7, 7)
negative numbers: sum_and_biggest(&[-4, -9]) => (-13, -4)
```

# Exercise: Count primes in parallel

`is_prime` is written for you and slow on purpose. Count the primes from 1 up to `limit`, sharing the work over `threads` threads.

To share fairly, thread 0 takes 1, 5, 9..., thread 1 takes 2, 6, 10... and so on (with four threads). `(start..=limit).step_by(threads)` does that. If each thread took one block instead, the one with the big numbers would work much longer.

hint: In a scope, make the threads: `(0..threads).map(|t| scope.spawn(move || (1 + t as u64..=limit).step_by(threads).filter(|n| is_prime(*n)).count()))`
hint: `collect` the handles into a `Vec` first, then join them all and add up the counts.

```start
use std::thread;

fn is_prime(n: u64) -> bool {
    n >= 2 && (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

fn count_primes(limit: u64, threads: usize) -> usize {
    todo!()
}

fn main() {
    println!("{}", count_primes(100, 4));
    println!("{}", thread::scope(|_| is_prime(7)));
}
```
```solution
use std::thread;

fn is_prime(n: u64) -> bool {
    n >= 2 && (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

fn count_primes(limit: u64, threads: usize) -> usize {
    thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|t| scope.spawn(move || (1 + t as u64..=limit).step_by(threads).filter(|n| is_prime(*n)).count()))
            .collect();
        workers.into_iter().map(|w| w.join().unwrap()).sum()
    })
}

fn main() {
    println!("{}", count_primes(100, 4));
    println!("{}", thread::scope(|_| is_prime(7)));
}
```
```check
primes up to 100: count_primes(100, 4) => 25
one thread gives the same: count_primes(100, 1) => 25
more threads than numbers: count_primes(3, 8) => 2
a bigger job: count_primes(20_000, 4) => 2262
```

# Exercise: Reports through a channel

Several shops each add up their own sales on their own thread and send `(shop name, total)` through one channel. Collect them all and return them sorted by name.

hint: Each thread needs its own copy of the sender: `let sender = sender.clone();` inside the loop, before `spawn`.
hint: `for (name, sales) in shops` gives you owned values, which `move` can take into the thread.
hint: Don't forget `drop(sender)` after the loop.

```start
use std::sync::mpsc;
use std::thread;

fn collect_reports(shops: Vec<(String, Vec<u32>)>) -> Vec<(String, u32)> {
    let (sender, receiver) = mpsc::channel::<(String, u32)>();
    todo!()
}

fn main() {
    let shops = vec![("Yaba".to_string(), vec![100, 200]), ("Ikeja".to_string(), vec![50])];
    println!("{:?}", collect_reports(shops));
    println!("{}", thread::spawn(|| "done").join().unwrap());
}
```
```solution
use std::sync::mpsc;
use std::thread;

fn collect_reports(shops: Vec<(String, Vec<u32>)>) -> Vec<(String, u32)> {
    let (sender, receiver) = mpsc::channel::<(String, u32)>();
    for (name, sales) in shops {
        let sender = sender.clone();
        thread::spawn(move || {
            let total = sales.iter().sum();
            sender.send((name, total)).unwrap();
        });
    }
    drop(sender);
    let mut reports: Vec<_> = receiver.iter().collect();
    reports.sort();
    reports
}

fn main() {
    let shops = vec![("Yaba".to_string(), vec![100, 200]), ("Ikeja".to_string(), vec![50])];
    println!("{:?}", collect_reports(shops));
    println!("{}", thread::spawn(|| "done").join().unwrap());
}
```
```check
two shops, sorted: collect_reports(vec![("Yaba".to_string(), vec![100, 200]), ("Ikeja".to_string(), vec![50])]) => vec![("Ikeja".to_string(), 50), ("Yaba".to_string(), 300)]
a shop with no sales: collect_reports(vec![("Epe".to_string(), vec![])]) => vec![("Epe".to_string(), 0)]
no shops at all: collect_reports(vec![]) => vec![]
```
