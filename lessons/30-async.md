# Async
stage: Doing things at once
learn: Say what `async` and `.await` do
learn: Know when to use async, and when threads
learn: Run several waiting jobs together
react: `await` looks the same, but a Rust future does nothing until something polls it. A Promise starts at once.

Threads are for working. Async is for waiting. A web server talking to 10,000 people spends most of its time waiting for slow networks. A thread each would use a lot of memory just to sit there. With async, one thread looks after thousands of waiting jobs and switches to whichever is ready.

- Lots of calculating, such as resizing photos: threads.
- Lots of waiting, such as networks, databases and timers: async.

## A future is a paused job

Calling an `async fn` runs nothing. It gives you a `Future`: a job that can be started, paused and continued. `.await` runs it to the end, and lets others work while it waits.

Something has to push futures along. That's called a runtime. Rust doesn't include one. Nearly everybody uses a crate called Tokio:

```text
#[tokio::main]
async fn main() {
    let page = fetch("https://example.com").await;
    println!("{page}");
}
```

The editor here only has the standard library, so we'll write a very small runtime ourselves. It takes about ten lines, and shows there's no magic.

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// Asks the future again and again until it's done.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

async fn price() -> u32 {
    println!("looking up the price");
    1500
}

async fn total(quantity: u32) -> u32 {
    price().await * quantity
}

fn main() {
    let future = total(2);
    println!("nothing has happened yet");
    println!("{}", block_on(future));
}
```
```output
nothing has happened yet
looking up the price
3000
```

Look at the order of the output. `total(2)` alone does nothing.

- `poll` asks: "are you done?" The answer is `Ready(value)` or `Pending`.
- `pin!` promises the future won't move in memory, since it may hold references to itself.
- A real runtime sleeps after `Pending`, until a `Waker` says it's worth asking again. Ours keeps asking, which is fine for learning, but keeps a core busy.

## Writing a future by hand

`Pending` means "not yet, let someone else go". This future needs a few polls before it's ready:

```rust
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Countdown(u32);

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<Self::Output> {
        if self.0 == 0 {
            return Poll::Ready("liftoff");
        }
        println!("{}", self.0);
        self.0 -= 1;
        context.waker().wake_by_ref(); // "ask me again soon"
        Poll::Pending
    }
}

fn main() {
    let mut future = pin!(async { Countdown(2).await.to_uppercase() });
    let mut context = Context::from_waker(Waker::noop());
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(text) => return println!("{text}"),
            Poll::Pending => println!("(others can work here)"),
        }
    }
}
```
```output
2
(others can work here)
1
(others can work here)
LIFTOFF
```

## Async blocks

You don't always need a whole function. `async { ... }` makes a future on the spot. Like closures, add `move` when it should take its variables along.

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn main() {
    let name = String::from("Ada");
    let mut job = pin!(async move {
        let greeting = async { "Hello" }.await;
        format!("{greeting}, {name}")
    });

    let mut context = Context::from_waker(Waker::noop());
    if let Poll::Ready(text) = job.as_mut().poll(&mut context) {
        println!("{text}"); // nothing to wait for, so one poll is enough
    }
}
```
```output
Hello, Ada
```

## One after another, or together

Two `.await`s in a row wait for the first, then start the second. If each waits a second, that takes two seconds. When they don't depend on each other, run them together. In Tokio you write `tokio::join!(a, b)`. You'll build your own `join` in the exercises.

```text
one after another          together
a.await   ████             a  ████
b.await       ████         b  ████
          2 seconds           1 second
```

> **Common mistakes.** Forgetting `.await`: nothing happens, and the compiler warns "futures do nothing unless you await or poll them". Doing long calculations in async code, or calling `thread::sleep` there. Both block the thread, and every other job on it stands still.

? What does `let job = save_file();` do if `save_file` is an `async fn`?
= It makes a future and runs nothing. The file is saved only when you `.await` it or give it to a runtime.

? You need to compress 200 big videos. Threads or async?
= Threads. It's calculation, not waiting. Async would give you no gain on one thread.

# Exercise: Your first async functions

Write two async functions. `unit_price` returns 250 for `"pen"`, 900 for `"book"`, and an error like `"no price for chair"` for anything else. `cost` awaits it and multiplies by the quantity.

`?` works in async functions just as you know it.

hint: `match item { "pen" => Ok(250), "book" => Ok(900), _ => Err(format!("no price for {item}")) }`
hint: `let price = unit_price(item).await?;`

```start
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn unit_price(item: &str) -> Result<u32, String> {
    todo!()
}

async fn cost(item: &str, quantity: u32) -> Result<u32, String> {
    todo!()
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

fn main() {
    println!("{:?}", block_on(unit_price("book")));
    println!("{:?}", block_on(cost("pen", 4)));
}
```
```solution
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn unit_price(item: &str) -> Result<u32, String> {
    match item {
        "pen" => Ok(250),
        "book" => Ok(900),
        _ => Err(format!("no price for {item}")),
    }
}

async fn cost(item: &str, quantity: u32) -> Result<u32, String> {
    let price = unit_price(item).await?;
    Ok(price * quantity)
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

fn main() {
    println!("{:?}", block_on(unit_price("book")));
    println!("{:?}", block_on(cost("pen", 4)));
}
```
```check
knows the prices: (block_on(unit_price("pen")), block_on(unit_price("book"))) => (Ok(250), Ok(900))
multiplies: block_on(cost("pen", 4)) => Ok(1000)
passes the error on: block_on(cost("chair", 1)) => Err("no price for chair".to_string())
```

# Exercise: A future that waits

Write a future by hand. `Wait { polls }` answers `Pending` that many times, and then `Ready` with the text `"done"`. `polls_needed` runs a future and counts how often it had to ask. A future that is ready at once needs 1.

hint: Follow `Countdown`: when `self.polls == 0` it's ready. Otherwise take 1 off, call `context.waker().wake_by_ref()` and return `Poll::Pending`.
hint: `polls_needed` is `block_on` with a counter.

```start
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Wait {
    polls: u32,
}

impl Future for Wait {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<Self::Output> {
        todo!()
    }
}

fn polls_needed<F: Future>(future: F) -> u32 {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    todo!()
}

fn main() {
    println!("{}", polls_needed(Wait { polls: 3 }));
    println!("{}", polls_needed(async { println!("{}", Wait { polls: 1 }.await) }));
}
```
```solution
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Wait {
    polls: u32,
}

impl Future for Wait {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<Self::Output> {
        if self.polls == 0 {
            return Poll::Ready("done");
        }
        self.polls -= 1;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

fn polls_needed<F: Future>(future: F) -> u32 {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    let mut polls = 1;
    while future.as_mut().poll(&mut context).is_pending() {
        polls += 1;
    }
    polls
}

fn main() {
    println!("{}", polls_needed(Wait { polls: 3 }));
    println!("{}", polls_needed(async { println!("{}", Wait { polls: 1 }.await) }));
}
```
```check
ready at once needs one: polls_needed(async { 5 }) => 1
waits as long as it should: polls_needed(Wait { polls: 3 }) => 4
says done: polls_needed(async { assert_eq!(Wait { polls: 0 }.await, "done") }) => 1
two in a row add up: polls_needed(async { Wait { polls: 2 }.await; Wait { polls: 3 }.await; }) => 6
```

# Exercise: Run two jobs together

Build your own `join`. It polls two futures in turn and finishes when both are done, returning both results. The proof that they really run together: waiting 2 and 3 polls takes 4 in total, not 6.

`std::future::poll_fn` turns a closure into a future, so you don't need a struct.

hint: Keep the results in two variables: `let mut first = None; let mut second = None;`. Never poll a future again after it was ready.
hint: In the closure: `if first.is_none() && let Poll::Ready(v) = a.as_mut().poll(context) { first = Some(v); }` and the same for `b`.
hint: At the end: `if first.is_some() && second.is_some() { Poll::Ready((first.take().unwrap(), second.take().unwrap())) } else { Poll::Pending }`

```start
use std::future::poll_fn;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn join<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let (mut a, mut b) = (pin!(a), pin!(b));
    todo!()
}

/// Answers Pending `polls` times, then gives its name.
async fn wait(name: &str, mut polls: u32) -> &str {
    poll_fn(|_| {
        if polls == 0 {
            return Poll::Ready(());
        }
        polls -= 1;
        Poll::Pending
    })
    .await;
    name
}

/// Runs a future. Returns its value and how many polls it took.
fn run<F: Future>(future: F) -> (F::Output, u32) {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    let mut polls = 1;
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return (value, polls),
            Poll::Pending => polls += 1,
        }
    }
}

fn main() {
    println!("{:?}", run(async { (wait("tea", 2).await, wait("toast", 3).await) }));
    println!("{:?}", run(join(wait("tea", 2), wait("toast", 3))));
}
```
```solution
use std::future::poll_fn;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn join<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let (mut a, mut b) = (pin!(a), pin!(b));
    let (mut first, mut second) = (None, None);
    poll_fn(|context| {
        if first.is_none() && let Poll::Ready(value) = a.as_mut().poll(context) {
            first = Some(value);
        }
        if second.is_none() && let Poll::Ready(value) = b.as_mut().poll(context) {
            second = Some(value);
        }
        if first.is_some() && second.is_some() {
            Poll::Ready((first.take().unwrap(), second.take().unwrap()))
        } else {
            Poll::Pending
        }
    })
    .await
}

/// Answers Pending `polls` times, then gives its name.
async fn wait(name: &str, mut polls: u32) -> &str {
    poll_fn(|_| {
        if polls == 0 {
            return Poll::Ready(());
        }
        polls -= 1;
        Poll::Pending
    })
    .await;
    name
}

/// Runs a future. Returns its value and how many polls it took.
fn run<F: Future>(future: F) -> (F::Output, u32) {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    let mut polls = 1;
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return (value, polls),
            Poll::Pending => polls += 1,
        }
    }
}

fn main() {
    println!("{:?}", run(async { (wait("tea", 2).await, wait("toast", 3).await) }));
    println!("{:?}", run(join(wait("tea", 2), wait("toast", 3))));
}
```
```check
gives both results: run(join(wait("tea", 0), wait("toast", 0))).0 => ("tea", "toast")
takes as long as the longest: run(join(wait("tea", 2), wait("toast", 3))) => (("tea", "toast"), 4)
the order doesn't matter: run(join(wait("tea", 5), wait("toast", 1))) => (("tea", "toast"), 6)
works with different types: run(join(async { 1 }, async { "one" })).0 => (1, "one")
```
