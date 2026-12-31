# Iterators
stage: Reusable code
learn: Replace loops with clear steps: `filter`, `map`, `sum`
learn: Know why nothing happens until you ask for a result
learn: Combine two lists, group and sort
react: The same `.map` and `.filter` you use in JSX. Rust joins the steps into one loop, so there's no new array between them.

You've written this loop many times: make a variable, go through a list, skip some items, change the others, add them up. Iterators name those steps, so you can see at a glance what is going on.

```rust
fn main() {
    let sales = [1200, 300, 4500, 800];

    // The loop you know
    let mut total = 0;
    for sale in &sales {
        if *sale >= 1000 {
            total += sale;
        }
    }
    println!("{total}");

    // The same, as steps
    let total: i32 = sales.iter().filter(|sale| **sale >= 1000).sum();
    println!("{total}");
}
```
```output
5700
5700
```

## Three parts

```text
sales.iter()          1. start: one item at a time
  .filter(...)        2. steps: as many as you like
  .map(...)
  .sum()              3. finish: a single result
```

The steps are lazy. They only describe what to do. Nothing runs until the finish asks for items. If you forget the finish, nothing happens, and the compiler warns you.

## The steps you'll use most

```rust
fn main() {
    let names = ["ada", "bayo", "chinedu", "di"];

    let long: Vec<&str> = names.iter().copied().filter(|n| n.len() > 3).collect();
    println!("{long:?}");

    let lengths: Vec<usize> = names.iter().map(|n| n.len()).collect();
    println!("{lengths:?}");

    let middle: Vec<&&str> = names.iter().skip(1).take(2).collect();
    println!("{middle:?}");

    for (i, name) in names.iter().enumerate() {
        print!("{i}:{name} ");
    }
    println!();
}
```
```output
["bayo", "chinedu"]
[3, 4, 7, 2]
["bayo", "chinedu"]
0:ada 1:bayo 2:chinedu 3:di 
```

`collect` puts the items into a collection. It can make many kinds, so you say which: `Vec<...>`, `String`, `HashMap<...>`.

About the `&&`: `.iter()` hands out references, and `filter` borrows those again. `.copied()` turns `&i32` back into `i32` and saves you the stars.

## The finishes you'll use most

```rust
fn main() {
    let scores = [64, 82, 45, 91];
    println!("{}", scores.iter().sum::<i32>());
    println!("{:?}", scores.iter().max());
    println!("{}", scores.iter().filter(|s| **s >= 50).count());
    println!("{}", scores.iter().any(|s| *s > 90)); // at least one?
    println!("{}", scores.iter().all(|s| *s > 50)); // every one?
    println!("{:?}", scores.iter().find(|s| **s < 50)); // the first match
    println!("{:?}", scores.iter().position(|s| *s == 45)); // where?
}
```
```output
282
Some(91)
3
true
false
Some(45)
Some(2)
```

`fold` can do any of these. It starts with a value and updates it for each item. Reach for it when no ready-made finish fits.

```rust
fn main() {
    let product = (1..=5).fold(1, |so_far, n| so_far * n);
    println!("{product}");
}
```
```output
120
```

## Two lists, and lists in lists

```rust
fn main() {
    let names = ["Ada", "Bayo"];
    let ages = [36, 19];
    for (name, age) in names.iter().zip(ages) {
        println!("{name} is {age}");
    }

    let words: Vec<&str> = ["one two", "three"].iter().flat_map(|line| line.split(' ')).collect();
    println!("{words:?}");
}
```
```output
Ada is 36
Bayo is 19
["one", "two", "three"]
```

## Stopping at the first problem

If each step gives a `Result`, `collect` can turn a list of results into one result for the whole list. It stops at the first error.

```rust
fn main() {
    let good: Result<Vec<i32>, _> = "1,2,3".split(',').map(|n| n.parse::<i32>()).collect();
    println!("{good:?}");
    let bad: Result<Vec<i32>, _> = "1,x,3".split(',').map(|n| n.parse::<i32>()).collect();
    println!("{bad:?}");
}
```
```output
Ok([1, 2, 3])
Err(ParseIntError { kind: InvalidDigit })
```

> **Common mistakes.** Forgetting to finish with `collect` or `sum`. Forgetting to say what to collect into, which gives "type annotations needed". And squeezing everything into one chain: if a plain loop is easier to read, use the loop. They're equally fast.

? What does `(1..=10).filter(|n| n % 3 == 0).map(|n| n * n).sum::<i32>()` give?
= `126`. It keeps 3, 6 and 9, squares them to 9, 36 and 81, and adds them up.

? What does `numbers.iter().map(|n| n * 2);` do, as a line on its own?
= Nothing. Iterators are lazy, and nothing asks for the results.

# Exercise: Sum of squares

Add the squares of the odd numbers in the list. For `[1, 2, 3]` that's 1 + 9 = 10. Do it as one chain, without `for`.

hint: `filter`, then `map`, then `sum`. A number is odd when `n % 2 != 0`.
hint: Start with `numbers.iter().copied()` so you work with plain numbers in `map`. In `filter` you still get a `&`, but `n % 2` works on that too.

```start
fn odd_squares(numbers: &[i32]) -> i32 {
    todo!()
}

fn main() {
    println!("{}", odd_squares(&[1, 2, 3]));
}
```
```solution
fn odd_squares(numbers: &[i32]) -> i32 {
    numbers.iter().copied().filter(|n| n % 2 != 0).map(|n| n * n).sum()
}

fn main() {
    println!("{}", odd_squares(&[1, 2, 3]));
}
```
```check
skips even numbers: odd_squares(&[1, 2, 3]) => 10
negative odd numbers count: odd_squares(&[-3, 4]) => 9
an empty list: odd_squares(&[]) => 0
```

# Exercise: Title case

Make the first letter of every word a capital and leave the rest alone: `"things fall apart"` becomes `"Things Fall Apart"`.

Write `capitalise` for one word first, then use it with `map` for all of them.

hint: In `capitalise`: `let mut letters = word.chars();` then `match letters.next()`. After taking the first, `letters.as_str()` is the rest.
hint: `Some(first) => first.to_uppercase().to_string() + letters.as_str()`
hint: Collect the words into a `Vec<String>` and use `.join(" ")`.

```start
fn capitalise(word: &str) -> String {
    todo!()
}

fn title_case(text: &str) -> String {
    todo!()
}

fn main() {
    println!("{} {}", capitalise("hello"), title_case("things fall apart"));
}
```
```solution
fn capitalise(word: &str) -> String {
    let mut letters = word.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().to_string() + letters.as_str(),
        None => String::new(),
    }
}

fn title_case(text: &str) -> String {
    text.split_whitespace().map(capitalise).collect::<Vec<String>>().join(" ")
}

fn main() {
    println!("{} {}", capitalise("hello"), title_case("things fall apart"));
}
```
```check
one word: capitalise("hello") => "Hello"
an empty word: capitalise("") => ""
a whole title: title_case("things fall apart") => "Things Fall Apart"
accents work: title_case("élan vital") => "Élan Vital"
```

# Exercise: Best sellers

Given sales as `(product, quantity)` pairs, where a product can appear more than once, return the names of the best `top` products, the highest total first. If two are equal, go by name.

hint: First add up the quantities in a `HashMap<&str, u32>` with `entry`.
hint: Then `let mut list: Vec<(&str, u32)> = totals.into_iter().collect();` and sort it.
hint: `list.sort_by_key(|(name, sold)| (std::cmp::Reverse(*sold), *name));` sorts high to low, then by name. Finish with `take(top)` and `map`.

```start
use std::collections::HashMap;

fn best_sellers<'a>(sales: &[(&'a str, u32)], top: usize) -> Vec<&'a str> {
    let mut totals: HashMap<&str, u32> = HashMap::new();
    todo!()
}

fn main() {
    let sales = [("rice", 5), ("yam", 9), ("rice", 6), ("salt", 1)];
    println!("{:?}", best_sellers(&sales, 2));
}
```
```solution
use std::collections::HashMap;

fn best_sellers<'a>(sales: &[(&'a str, u32)], top: usize) -> Vec<&'a str> {
    let mut totals: HashMap<&str, u32> = HashMap::new();
    for (name, quantity) in sales {
        *totals.entry(name).or_insert(0) += quantity;
    }
    let mut list: Vec<(&str, u32)> = totals.into_iter().collect();
    list.sort_by_key(|(name, sold)| (std::cmp::Reverse(*sold), *name));
    list.into_iter().take(top).map(|(name, _)| name).collect()
}

fn main() {
    let sales = [("rice", 5), ("yam", 9), ("rice", 6), ("salt", 1)];
    println!("{:?}", best_sellers(&sales, 2));
}
```
```check
adds up repeats: best_sellers(&[("rice", 5), ("yam", 9), ("rice", 6)], 1) => vec!["rice"]
highest first: best_sellers(&[("a", 1), ("b", 3), ("c", 2)], 3) => vec!["b", "c", "a"]
equal ones go by name: best_sellers(&[("yam", 2), ("egg", 2)], 2) => vec!["egg", "yam"]
asks for more than there are: best_sellers(&[("a", 1)], 5) => vec!["a"]
```
