# Box and types that contain themselves
stage: Bigger programs
learn: Put a value on the heap with `Box`
learn: Build trees and other nested data
learn: Write functions that call themselves
react: Like the tree of elements that JSX builds, where any node can hold more nodes.

A folder contains files and other folders, which contain more folders. A comment has replies, which have replies. Data like this contains more of itself, and Rust needs one new tool for it.

## The problem

To store a value, Rust must know how much room it takes. How big is this one?

```rust fails
enum Chain {
    Link(i32, Chain),
    End,
}

fn main() {
    let _ = Chain::Link(1, Chain::End);
}
```
```output
error[E0072]: recursive type `Chain` has infinite size
```

A `Chain` contains a `Chain`, which contains a `Chain`. It has no size. The compiler says so, and suggests the answer.

## Box

`Box<T>` puts a value somewhere else in memory, called the heap, and holds only its address. An address always has the same small size, so the problem is gone. The `Box` owns the value and cleans it up as usual.

```rust
enum Chain {
    Link(i32, Box<Chain>),
    End,
}

use Chain::{End, Link};

fn sum(chain: &Chain) -> i32 {
    match chain {
        Link(value, rest) => value + sum(rest),
        End => 0,
    }
}

fn main() {
    let chain = Link(1, Box::new(Link(2, Box::new(Link(3, Box::new(End))))));
    println!("{}", sum(&chain));
}
```
```output
6
```

```text
Without Box: a value inside itself, with no end
  [ 1 [ 2 [ 3 ... ] ] ]

With Box: each part is small and points at the next
  [ 1 | ●─]──► [ 2 | ●─]──► [ 3 | ●─]──► End
```

## Functions that call themselves

`sum` calls `sum`. That's called recursion, and it fits nested data perfectly. It needs two things:

- A case that ends it. Here, `End` is 0.
- A case that does a bit of work and leaves a smaller rest. Here, this value plus the sum of the rest.

Don't try to follow every call in your head. Trust that `sum(rest)` gives the sum of the rest, and only check that this one step is right.

## Trees

In a tree, each node can have several below it. When there can be any number, use a `Vec`. It already keeps its items on the heap, so you don't need a `Box`.

```rust
struct Comment {
    text: String,
    replies: Vec<Comment>,
}

fn comment(text: &str, replies: Vec<Comment>) -> Comment {
    Comment { text: text.to_string(), replies }
}

fn show(c: &Comment, depth: usize) {
    println!("{}{}", "  ".repeat(depth), c.text);
    for reply in &c.replies {
        show(reply, depth + 1);
    }
}

fn main() {
    let thread = comment("Who is coming?", vec![
        comment("Me", vec![comment("Great!", vec![])]),
        comment("I can't", vec![]),
    ]);
    show(&thread, 0);
}
```
```output
Who is coming?
  Me
    Great!
  I can't
```

When there are exactly two below, or perhaps none, use `Option<Box<Node>>`. A binary search tree keeps smaller values on the left and bigger ones on the right:

```rust
#[derive(Default)]
struct Tree {
    root: Option<Box<Node>>,
}
struct Node {
    value: i32,
    left: Tree,
    right: Tree,
}

impl Tree {
    fn insert(&mut self, value: i32) {
        match &mut self.root {
            None => self.root = Some(Box::new(Node { value, left: Tree::default(), right: Tree::default() })),
            Some(node) if value < node.value => node.left.insert(value),
            Some(node) => node.right.insert(value),
        }
    }

    fn print_sorted(&self) {
        if let Some(node) = &self.root {
            node.left.print_sorted();
            print!("{} ", node.value);
            node.right.print_sorted();
        }
    }
}

fn main() {
    let mut tree = Tree::default();
    for n in [5, 2, 8, 1, 9] {
        tree.insert(n);
    }
    tree.print_sorted();
    println!();
}
```
```output
1 2 5 8 9 
```

> **Common mistakes.** Putting a `Box` around everything. A plain value is faster and simpler. You need `Box` for types that contain themselves, and for `dyn Trait`, which comes later.

? Why does `Vec<Comment>` work inside `Comment` without a `Box`?
= A `Vec` keeps its items on the heap and is itself a small, fixed size. It already does what `Box` would do.

? What happens if a recursive function has no case that ends it?
= It calls itself until it runs out of stack memory, and the program crashes.

# Exercise: Count and measure a chain

Write `len`, the number of links, and `biggest`, which returns the biggest value or `None` for an empty chain. Use recursion for both.

hint: `len`: `End => 0` and `Link(_, rest) => 1 + rest.len()`.
hint: `biggest`: ask the rest first. `match rest.biggest() { Some(b) if b > *value => Some(b), _ => Some(*value) }`

```start
enum Chain {
    Link(i32, Box<Chain>),
    End,
}

use Chain::{End, Link};

impl Chain {
    fn len(&self) -> usize {
        todo!()
    }

    fn biggest(&self) -> Option<i32> {
        todo!()
    }
}

fn chain(values: &[i32]) -> Chain {
    match values {
        [first, rest @ ..] => Link(*first, Box::new(chain(rest))),
        [] => End,
    }
}

fn main() {
    let c = chain(&[4, 9, 2]);
    println!("{} {:?}", c.len(), c.biggest());
}
```
```solution
enum Chain {
    Link(i32, Box<Chain>),
    End,
}

use Chain::{End, Link};

impl Chain {
    fn len(&self) -> usize {
        match self {
            Link(_, rest) => 1 + rest.len(),
            End => 0,
        }
    }

    fn biggest(&self) -> Option<i32> {
        match self {
            End => None,
            Link(value, rest) => match rest.biggest() {
                Some(b) if b > *value => Some(b),
                _ => Some(*value),
            },
        }
    }
}

fn chain(values: &[i32]) -> Chain {
    match values {
        [first, rest @ ..] => Link(*first, Box::new(chain(rest))),
        [] => End,
    }
}

fn main() {
    let c = chain(&[4, 9, 2]);
    println!("{} {:?}", c.len(), c.biggest());
}
```
```check
counts the links: chain(&[4, 9, 2]).len() => 3
an empty chain has none: chain(&[]).len() => 0
finds the biggest: chain(&[4, 9, 2]).biggest() => Some(9)
all negative: chain(&[-4, -9]).biggest() => Some(-4)
nothing in it: chain(&[]).biggest() => None
```

# Exercise: A calculator tree

A sum like `(2 + 3) * 4` can be stored as a tree. Write `evaluate`, which works it out, and `show`, which turns it back into text with brackets around every operation: `((2 + 3) * 4)`.

hint: `Num(n) => *n` ends it. `Add(a, b) => evaluate(a) + evaluate(b)` does one step.
hint: `Add(a, b) => format!("({} + {})", show(a), show(b))`

```start
enum Expr {
    Num(i32),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

use Expr::{Add, Mul, Num};

fn evaluate(expr: &Expr) -> i32 {
    todo!()
}

fn show(expr: &Expr) -> String {
    todo!()
}

/// (2 + 3) * 4
fn example() -> Expr {
    Mul(Box::new(Add(Box::new(Num(2)), Box::new(Num(3)))), Box::new(Num(4)))
}

fn main() {
    println!("{} = {}", show(&example()), evaluate(&example()));
}
```
```solution
enum Expr {
    Num(i32),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

use Expr::{Add, Mul, Num};

fn evaluate(expr: &Expr) -> i32 {
    match expr {
        Num(n) => *n,
        Add(a, b) => evaluate(a) + evaluate(b),
        Mul(a, b) => evaluate(a) * evaluate(b),
    }
}

fn show(expr: &Expr) -> String {
    match expr {
        Num(n) => n.to_string(),
        Add(a, b) => format!("({} + {})", show(a), show(b)),
        Mul(a, b) => format!("({} * {})", show(a), show(b)),
    }
}

/// (2 + 3) * 4
fn example() -> Expr {
    Mul(Box::new(Add(Box::new(Num(2)), Box::new(Num(3)))), Box::new(Num(4)))
}

fn main() {
    println!("{} = {}", show(&example()), evaluate(&example()));
}
```
```check
a single number: (evaluate(&Num(7)), show(&Num(7))) => (7, "7".to_string())
works it out: evaluate(&example()) => 20
shows it: show(&example()) => "((2 + 3) * 4)"
```

# Exercise: Search the tree

Finish the search tree. `insert` should ignore a value that is already there and return whether it was added. `contains` should use the order: at each node, go only left or only right. `depth` is the number of levels, and 0 for an empty tree.

hint: Compare with `match value.cmp(&node.value) { Less => ..., Greater => ..., Equal => ... }`. The names are already brought in.
hint: Depth is `1 + node.left.depth().max(node.right.depth())`.

```start
use std::cmp::Ordering::{Equal, Greater, Less};

#[derive(Default)]
struct Tree {
    root: Option<Box<Node>>,
}
struct Node {
    value: i32,
    left: Tree,
    right: Tree,
}

impl Tree {
    fn insert(&mut self, value: i32) -> bool {
        todo!()
    }

    fn contains(&self, value: i32) -> bool {
        todo!()
    }

    fn depth(&self) -> usize {
        todo!()
    }
}

fn tree(values: &[i32]) -> Tree {
    let mut tree = Tree::default();
    for &value in values {
        tree.insert(value);
    }
    tree
}

fn main() {
    let t = tree(&[5, 2, 8, 1]);
    println!("{} {} {}", t.contains(8), t.contains(7), t.depth());
}
```
```solution
use std::cmp::Ordering::{Equal, Greater, Less};

#[derive(Default)]
struct Tree {
    root: Option<Box<Node>>,
}
struct Node {
    value: i32,
    left: Tree,
    right: Tree,
}

impl Tree {
    fn insert(&mut self, value: i32) -> bool {
        let Some(node) = &mut self.root else {
            self.root = Some(Box::new(Node { value, left: Tree::default(), right: Tree::default() }));
            return true;
        };
        match value.cmp(&node.value) {
            Less => node.left.insert(value),
            Greater => node.right.insert(value),
            Equal => false,
        }
    }

    fn contains(&self, value: i32) -> bool {
        let Some(node) = &self.root else {
            return false;
        };
        match value.cmp(&node.value) {
            Less => node.left.contains(value),
            Greater => node.right.contains(value),
            Equal => true,
        }
    }

    fn depth(&self) -> usize {
        match &self.root {
            Some(node) => 1 + node.left.depth().max(node.right.depth()),
            None => 0,
        }
    }
}

fn tree(values: &[i32]) -> Tree {
    let mut tree = Tree::default();
    for &value in values {
        tree.insert(value);
    }
    tree
}

fn main() {
    let t = tree(&[5, 2, 8, 1]);
    println!("{} {} {}", t.contains(8), t.contains(7), t.depth());
}
```
```check
finds what's there: { let t = tree(&[5, 2, 8, 1]); (t.contains(1), t.contains(8)) } => (true, true)
and not what isn't: tree(&[5, 2, 8]).contains(7) => false
an empty tree: (Tree::default().contains(1), Tree::default().depth()) => (false, 0)
says no to a repeat: { let mut t = tree(&[5]); (t.insert(6), t.insert(6)) } => (true, false)
measures the levels: tree(&[5, 2, 8, 1]).depth() => 3
values in order make a long tree: tree(&[1, 2, 3, 4]).depth() => 4
```
