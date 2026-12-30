//! title: Async from the inside
//! stage: Advanced
//! react: `await` looks the same, but a Rust future does nothing until something polls it. A Promise starts at once.
//! try: Create `countdown("lazy", 3)` without awaiting it. Nothing is printed, and the compiler warns you.
//! try: Change a countdown from 3 to 6 and count the polls.
//!
//! An `async fn` returns a `Future`: a paused piece of work. An executor polls it, and it
//! answers `Ready` or `Pending`. When it can go on, it wakes the executor.
//!
//! Real apps use an executor such as Tokio, which runs the Rustic server. This lesson builds
//! a tiny one, so you can see there's no magic.

use std::pin::{Pin, pin};
use std::sync::Arc;
use std::task::{Context, Poll, Wake};
use std::thread::{self, Thread};

struct WakeThread(Thread);
impl Wake for WakeThread {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// The whole executor: poll, sleep until woken, repeat.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Arc::new(WakeThread(thread::current())).into();
    let mut context = Context::from_waker(&waker);
    let mut polls = 0;
    loop {
        polls += 1;
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => {
                println!("done after {polls} polls");
                return value;
            }
            Poll::Pending => thread::park(),
        }
    }
}

struct Countdown { name: &'static str, left: u32 }
impl Future for Countdown {
    type Output = &'static str;
    fn poll(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<Self::Output> {
        if self.left == 0 {
            return Poll::Ready(self.name);
        }
        println!("{} {}", self.name, self.left);
        self.left -= 1;
        context.waker().wake_by_ref(); // ready to go again straight away
        Poll::Pending
    }
}

async fn countdown(name: &'static str, from: u32) -> String {
    let finished = Countdown { name, left: from }.await;
    format!("{finished} finished")
}

async fn launch() -> String {
    let first = countdown("engine", 3).await;
    let second = countdown("doors", 2).await;
    format!("{first}, {second}")
}

fn main() {
    println!("{}", block_on(launch()));
}
