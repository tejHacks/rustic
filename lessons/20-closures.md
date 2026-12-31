# Closures
stage: Reusable code
learn: Write small functions without a name
learn: Use variables from outside inside them
learn: Pass functions to functions
react: Arrow functions. `|x| x + 1` is `x => x + 1`. Unlike in JavaScript, Rust checks who owns the variables a closure uses, so there are no stale closures.

A closure is a small function you write right where you need it. The inputs go between `|` and `|`, and the answer follows. You usually don't write types, because Rust works them out.

```rust
fn main() {
    let double = |n| n * 2;
    println!("{}", double(21));

    let add = |a: i32, b: i32| a + b; // types are allowed
    println!("{}", add(2, 3));

    let describe = |n: i32| {
        // several lines need braces
        let kind = if n % 2 == 0 { "even" } else { "odd" };
        format!("{n} is {kind}")
    };
    println!("{}", describe(7));
}
```
```output
42
5
7 is odd
```

## They can see the variables around them

This is what a normal `fn` can't do. A closure can use variables from the place where you wrote it. That's called capturing.

```rust
fn main() {
    let rate = 1.075;
    let with_vat = |price: f64| price * rate; // uses rate from outside
    println!("{:.2}", with_vat(1000.0));

    let mut count = 0;
    let mut tap = || count += 1; // changes count, so tap is mut
    tap();
    tap();
    println!("{count}");
}
```
```output
1075.00
2
```

A closure borrows what it uses, following the rules you know. The first only reads `rate`, like a `&`. The second changes `count`, like a `&mut`, so nothing else can touch `count` until `tap` is finished.

## Giving closures to functions

Many functions want to be told how to do something, and a closure is how you tell them. You used `.map(|n| n * 2)` on an `Option` before. Sorting is another good example:

```rust
fn main() {
    let mut people = vec![("Ada", 36), ("Bayo", 19), ("Chi", 27)];
    people.sort_by_key(|person| person.1);
    println!("{people:?}");

    people.retain(|person| person.1 >= 20); // keep only these
    println!("{people:?}");
}
```
```output
[("Bayo", 19), ("Chi", 27), ("Ada", 36)]
[("Chi", 27), ("Ada", 36)]
```

## Functions of your own that take a closure

Use `impl Fn(input) -> output` as the parameter type. There are three of these traits, and they match the three kinds of borrowing:

- `Fn`: only reads what it captured. Can be called many times.
- `FnMut`: changes something it captured. Can be called many times.
- `FnOnce`: uses something up. Can be called once.

```rust
fn apply_twice(f: impl Fn(i32) -> i32, value: i32) -> i32 {
    f(f(value))
}

fn repeat(times: u32, mut action: impl FnMut()) {
    for _ in 0..times {
        action();
    }
}

fn main() {
    println!("{}", apply_twice(|n| n + 10, 1));

    let mut line = String::new();
    repeat(3, || line.push('*'));
    println!("{line}");
}
```
```output
21
***
```

## Returning a closure, and move

A closure that outlives the function it was made in can't borrow that function's variables, because they'll be gone. `move` makes it take them along instead.

```rust
fn multiplier(by: i32) -> impl Fn(i32) -> i32 {
    move |n| n * by
}

fn main() {
    let triple = multiplier(3);
    println!("{} {}", triple(5), triple(10));
}
```
```output
15 30
```

> **Common mistakes.** Forgetting `mut` on a variable that holds a closure which changes something. Forgetting `move` when you return a closure or give it to a thread. The error message suggests it.

? What can a closure do that a normal `fn` can't?
= Use variables from the code around it.

? Your closure pushes to a `Vec` from outside. `Fn` or `FnMut`?
= `FnMut`, because it changes something it captured.

# Exercise: Sort the shopping list

Sort the products by price, cheapest first. If two cost the same, put them in alphabetical order.

hint: `sort_by_key` can sort by a tuple: it compares the first part, and uses the second when they're equal.
hint: `products.sort_by_key(|p| (p.1, p.0));`

```start
fn sort_products(products: &mut Vec<(&str, u32)>) {
    todo!()
}

fn main() {
    let mut products = vec![("rice", 900), ("salt", 100), ("beans", 900)];
    sort_products(&mut products);
    println!("{products:?}");
}
```
```solution
fn sort_products(products: &mut Vec<(&str, u32)>) {
    products.sort_by_key(|p| (p.1, p.0));
}

fn main() {
    let mut products = vec![("rice", 900), ("salt", 100), ("beans", 900)];
    sort_products(&mut products);
    println!("{products:?}");
}
```
```check
cheapest first: { let mut p = vec![("b", 30), ("a", 10), ("c", 20)]; sort_products(&mut p); p } => vec![("a", 10), ("c", 20), ("b", 30)]
same price goes by name: { let mut p = vec![("rice", 900), ("beans", 900)]; sort_products(&mut p); p } => vec![("beans", 900), ("rice", 900)]
```

# Exercise: Keep what fits

Write your own filter. Return the numbers for which `test` gives `true`, in the same order. Use a loop, not `.filter`.

hint: Make an empty `Vec`, loop with `for &n in numbers`, and push when `test(n)` is true.
hint: You call a closure like a function: `if test(n) { ... }`

```start
fn keep(numbers: &[i32], test: impl Fn(i32) -> bool) -> Vec<i32> {
    todo!()
}

fn main() {
    let limit = 10;
    println!("{:?}", keep(&[4, 25, 11, 8], |n| n > limit));
}
```
```solution
fn keep(numbers: &[i32], test: impl Fn(i32) -> bool) -> Vec<i32> {
    let mut kept = Vec::new();
    for &n in numbers {
        if test(n) {
            kept.push(n);
        }
    }
    kept
}

fn main() {
    let limit = 10;
    println!("{:?}", keep(&[4, 25, 11, 8], |n| n > limit));
}
```
```check
keeps big numbers: keep(&[4, 25, 11, 8], |n| n > 10) => vec![25, 11]
keeps even numbers: keep(&[1, 2, 3, 4], |n| n % 2 == 0) => vec![2, 4]
keeps nothing: keep(&[1, 2], |_| false) => Vec::<i32>::new()
can use a variable from outside: { let secret = 7; keep(&[5, 7, 9], |n| n == secret) } => vec![7]
```

# Exercise: Discount maker

`discount(percent)` returns a closure that takes that percentage off a price. The shop then keeps it and uses it on many prices. The starting closure changes nothing.

`best_of` takes two closures and a price, and returns the lower result.

hint: The returned closure uses `percent` after `discount` has ended, so it needs `move`.
hint: `move |price| price - price * percent / 100`

```start
fn discount(percent: u32) -> impl Fn(u32) -> u32 {
    |price| price
}

fn best_of(a: impl Fn(u32) -> u32, b: impl Fn(u32) -> u32, price: u32) -> u32 {
    todo!()
}

fn main() {
    let student = discount(10);
    println!("{} {}", student(2000), student(500));
    println!("{}", best_of(student, |price| price - 100, 2000));
}
```
```solution
fn discount(percent: u32) -> impl Fn(u32) -> u32 {
    move |price| price - price * percent / 100
}

fn best_of(a: impl Fn(u32) -> u32, b: impl Fn(u32) -> u32, price: u32) -> u32 {
    a(price).min(b(price))
}

fn main() {
    let student = discount(10);
    println!("{} {}", student(2000), student(500));
    println!("{}", best_of(student, |price| price - 100, 2000));
}
```
```check
takes 10 percent off: discount(10)(2000) => 1800
no discount: discount(0)(500) => 500
one closure, many prices: { let half = discount(50); (half(100), half(80)) } => (50, 40)
picks the first when it's lower: best_of(discount(50), |p| p - 1, 100) => 50
picks the second when it's lower: best_of(discount(1), |p| p - 60, 100) => 40
```
