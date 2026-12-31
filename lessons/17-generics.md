# Generics
stage: Reusable code
learn: Write one function that works for many types
learn: Say what those types must be able to do
learn: Make your own generic struct
react: The same idea as TypeScript's `<T>`, as in `useState<string>`. Rust makes a fast, separate version for each type you use.

Say you want the last item of a list. For numbers you'd write one function, and for text another, with exactly the same body. Generics let you write it once and leave the type open.

```rust
fn last<T>(items: &[T]) -> Option<&T> {
    if items.is_empty() { None } else { Some(&items[items.len() - 1]) }
}

fn main() {
    println!("{:?}", last(&[1, 2, 3]));
    println!("{:?}", last(&["a", "b"]));
    println!("{:?}", last::<i32>(&[]));
}
```
```output
Some(3)
Some("b")
None
```

`<T>` after the name says: "there's some type, call it T". Rust works out what `T` is each time you call the function. You've been using generic types all along: `Vec<T>`, `Option<T>`, `HashMap<K, V>`.

## Saying what T must be able to do

`T` could be anything, so by default you can do almost nothing with it. This doesn't compile, because some types can't be compared:

```rust fails
fn biggest<T>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn main() {
    println!("{}", biggest(3, 9));
}
```
```output
error[E0369]: binary operation `>` cannot be applied to type `T`
```

The error suggests the fix: a bound. `T: PartialOrd` means "any type that can be put in order".

```rust
use std::fmt::Display;

fn biggest<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

// Long bounds read better in a `where`
fn announce<T>(label: &str, value: T)
where
    T: Display,
{
    println!("{label}: {value}");
}

fn main() {
    announce("number", biggest(3, 9));
    announce("text", biggest("apple", "banana"));
    announce("decimal", biggest(1.5, 0.2));
}
```
```output
number: 9
text: banana
decimal: 1.5
```

The bounds you'll use most:

- `Display`: can be printed with `{}`
- `Debug`: can be printed with `{:?}`
- `PartialEq`: can be compared with `==`
- `PartialOrd`: can be compared with `<` and `>`
- `Clone`, `Copy`: can be copied
- `Eq + Hash`: can be a key in a `HashMap`

Join several with `+`, as in `T: Display + Clone`.

## Generic structs

```rust
#[derive(Debug)]
struct Pair<A, B> {
    left: A,
    right: B,
}

impl<A, B> Pair<A, B> {
    fn swap(self) -> Pair<B, A> {
        Pair { left: self.right, right: self.left }
    }
}

fn main() {
    let pair = Pair { left: "age", right: 30 };
    println!("{pair:?}");
    println!("{:?}", pair.swap());
}
```
```output
Pair { left: "age", right: 30 }
Pair { left: 30, right: "age" }
```

The `<A, B>` appears twice in `impl<A, B> Pair<A, B>`. The first introduces the names, and the second uses them.

This costs nothing when the program runs. The compiler writes out a separate version for every type you use, as if you had done it by hand.

> **Common mistakes.** Making everything generic at once. Write it for one type first. When you need it for a second, change the type to `T` and add the bounds the compiler asks for.

? What does `fn show<T: Debug>(item: T)` promise and demand?
= It works for any type, as long as the type can be printed with `{:?}`.

? Can one `Vec<T>` hold both numbers and text?
= No. `T` is one type for the whole list. To mix, put the kinds in an enum and make a `Vec` of that.

# Exercise: Smallest and biggest

Return the smallest and biggest item of a list as a tuple, or `None` for an empty list. It must work for numbers, decimals and text, so add a bound to `T`. You'll also need to copy items out of the list.

hint: The bound is `T: PartialOrd + Copy`.
hint: Start both with `let mut low = *items.first()?;` and `let mut high = low;`, then loop with `for &item in items`.

```start
fn range<T: Copy>(items: &[T]) -> Option<(T, T)> {
    todo!()
}

fn main() {
    println!("{:?}", range(&[4, 9, 2]));
    println!("{:?}", range(&["pear", "apple", "yam"]));
}
```
```solution
fn range<T: PartialOrd + Copy>(items: &[T]) -> Option<(T, T)> {
    let mut low = *items.first()?;
    let mut high = low;
    for &item in items {
        if item < low {
            low = item;
        }
        if item > high {
            high = item;
        }
    }
    Some((low, high))
}

fn main() {
    println!("{:?}", range(&[4, 9, 2]));
    println!("{:?}", range(&["pear", "apple", "yam"]));
}
```
```check
whole numbers: range(&[4, 9, 2]) => Some((2, 9))
decimals: range(&[1.5, -0.5]) => Some((-0.5, 1.5))
text: range(&["pear", "apple", "yam"]) => Some(("apple", "yam"))
one item is both: range(&[7]) => Some((7, 7))
an empty list: range::<i32>(&[]) => None
```

# Exercise: A stack

A stack is a pile: you put things on top and take them off the top. Finish this one so it works for any type. `peek` looks at the top item without removing it.

hint: The end of the `Vec` is the top, so use its `push`, `pop` and `last`. `pop` and `last` already return an `Option`.
hint: `fn peek(&self) -> Option<&T> { self.items.last() }`

```start
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Stack<T> {
        Stack { items: Vec::new() }
    }

    fn push(&mut self, item: T) {
        todo!()
    }

    fn pop(&mut self) -> Option<T> {
        todo!()
    }

    fn peek(&self) -> Option<&T> {
        todo!()
    }

    fn len(&self) -> usize {
        todo!()
    }
}

fn main() {
    let mut plates = Stack::new();
    plates.push("blue");
    plates.push("red");
    println!("{:?} on top of {}", plates.peek(), plates.len());
    println!("{:?} {:?} {:?}", plates.pop(), plates.pop(), plates.pop());
}
```
```solution
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Stack<T> {
        Stack { items: Vec::new() }
    }

    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    fn len(&self) -> usize {
        self.items.len()
    }
}

fn main() {
    let mut plates = Stack::new();
    plates.push("blue");
    plates.push("red");
    println!("{:?} on top of {}", plates.peek(), plates.len());
    println!("{:?} {:?} {:?}", plates.pop(), plates.pop(), plates.pop());
}
```
```check
last in, first out: { let mut s = Stack::new(); s.push(1); s.push(2); (s.pop(), s.pop()) } => (Some(2), Some(1))
empty gives None: Stack::<i32>::new().pop() => None
peek leaves it there: { let mut s = Stack::new(); s.push('a'); let top = s.peek().copied(); (top, s.len()) } => (Some('a'), 1)
works for text: { let mut s = Stack::new(); s.push(String::from("hi")); s.pop() } => Some(String::from("hi"))
```

# Exercise: Count anything

In an earlier lesson you counted words. Write it once for every type: count how often each item appears. This time the signature isn't complete. Run it, and let the compiler tell you which bounds a `HashMap` key needs.

hint: A key must be comparable and hashable: `Eq + Hash`. `Hash` is already brought in with `use`.
hint: `fn count<T: Eq + Hash + Copy>(items: &[T]) -> HashMap<T, usize>`

```start broken
use std::collections::HashMap;
use std::hash::Hash;

fn count<T>(items: &[T]) -> HashMap<T, usize> {
    let mut counts = HashMap::new();
    for &item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}

fn main() {
    println!("{}", count(&[1, 2, 1])[&1]);
    println!("{}", count(&['x', 'y'])[&'y']);
}
```
```solution
use std::collections::HashMap;
use std::hash::Hash;

fn count<T: Eq + Hash + Copy>(items: &[T]) -> HashMap<T, usize> {
    let mut counts = HashMap::new();
    for &item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}

fn main() {
    println!("{}", count(&[1, 2, 1])[&1]);
    println!("{}", count(&['x', 'y'])[&'y']);
}
```
```check
counts numbers: count(&[1, 2, 1])[&1] => 2
counts characters: count(&['x', 'y', 'y', 'y'])[&'y'] => 3
counts text: count(&["yes", "no", "yes"])["yes"] => 2
```
