//! title: Generics
//! stage: Going deeper
//! react: The same `<T>` as `useState<T>()` in TypeScript. But Rust makes a separate fast version for each type you use.
//! try: Push a `String` onto the number stack and read the error.
//! try: Add a `len(&self) -> usize` method.
//!
//! Generics let one piece of code work for many types. `T` stands for "some type".
//!
//! If the code needs to do something with `T`, such as compare it, you say so with a bound:
//! `T: PartialOrd`. The compiler then checks both sides of the promise. There's no cost when
//! the program runs.

fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut best = *items.first()?;
    for &item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

#[derive(Debug, Default)]
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn push(&mut self, item: T) -> &mut Self {
        self.items.push(item);
        self // allows chaining
    }
    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }
}

fn main() {
    println!("{:?} {:?} {:?}", largest(&[3, 9, 4]), largest(&[1.5, 0.2]), largest(&['x', 'b']));
    println!("{:?}", largest::<i32>(&[]));

    let mut stack = Stack::default();
    stack.push(1).push(2).push(3);
    println!("popped {:?}, left {stack:?}", stack.pop());
}
