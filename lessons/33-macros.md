# Writing macros
stage: Advanced
learn: Read and write `macro_rules!`
learn: Accept any number of arguments
learn: Know when a function is the better choice
react: Like a small Babel plugin: you match a pattern in the code and replace it with other code before it's compiled.

You've used macros since line one: `println!`, `vec!`, `format!`, `assert_eq!`. They can do what functions can't: take any number of arguments, create code, and check a text before the program runs. That's what the `!` warns you about.

A macro is a pattern and a template. It looks at the code you wrote between the brackets, and writes other code in its place.

```rust
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

fn main() {
    println!("{}", square!(7)); // becomes 7 * 7
    println!("{}", square!(2 + 1)); // the whole 2 + 1 counts as one value
}
```
```output
49
9
```

- `$x:expr` matches any expression, a piece of code with a value, and names it `$x`.
- After `=>` comes the code to put in its place.

There are other kinds of pieces: `ident` is a name, `ty` is a type, `literal` is a plain value such as `5` or `"text"`, and `block` is code in braces.

## Any number of arguments

`$( ... ),*` means "this, repeated, with commas between". The same `$( ... )*` in the template writes something for each one. This is how `vec!` works, more or less:

```rust
macro_rules! list {
    ($($item:expr),* $(,)?) => {{
        let mut v = Vec::new();
        $( v.push($item); )*
        v
    }};
}

fn main() {
    let v = list![1, 2, 3];
    println!("{v:?}");
    let names = list!["Ada", "Bayo",]; // a comma at the end is fine
    println!("{}", names.len());
}
```
```output
[1, 2, 3]
2
```

- `$(,)?` allows one comma at the end. `?` means zero or one, `*` zero or more, and `+` one or more.
- The double braces: the outer pair belongs to the macro, and the inner pair makes a block, so `v` has its own scope.

## Several patterns

A macro can have many arms, tried from top to bottom like `match`. It can also use itself.

```rust
macro_rules! biggest {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let (a, b) = ($x, biggest!($($rest),+));
        if a > b { a } else { b }
    }};
}

fn main() {
    println!("{}", biggest!(3));
    println!("{}", biggest!(3, 9, 4, 7));
}
```
```output
3
9
```

## Writing whole items

Macros can create structs, functions and `impl` blocks. This saves you from typing the same thing for many types.

```rust
trait Describe {
    fn describe() -> String;
}

macro_rules! describe {
    ($($type:ty => $text:literal),* $(,)?) => {
        $(
            impl Describe for $type {
                fn describe() -> String {
                    format!("{} takes {} bytes", $text, size_of::<$type>())
                }
            }
        )*
    };
}

describe! {
    u8 => "a small number",
    f64 => "a decimal",
}

fn main() {
    println!("{}", u8::describe());
    println!("{}", f64::describe());
}
```
```output
a small number takes 1 bytes
a decimal takes 8 bytes
```

`#[derive(Debug)]` is a macro as well, of a stronger kind called procedural. Those are small programs that read and write code. You'll use many and write few.

> **Common mistakes.** Writing a macro where a function would do. Functions have types, better errors and help in your editor. Also, using `$x` twice in the template: if someone passes `next_ticket()`, it runs twice. Store it in a variable first.

? What does `square!(next())` do with the first macro on this page?
= It becomes `next() * next()`, so `next` runs twice. A safer version stores the value first.

? What does `$( ... );+` match?
= One or more of something, with semicolons between.

# Exercise: Square once

Fix `square!` so the expression inside runs only once. `calls` proves it.

hint: Use double braces so you can write a `let` inside: `=> {{ ... }}`.
hint: `let value = $x; value * value`

```start
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

/// Squares the next number, and says how many times it asked for one.
fn calls() -> (i32, i32) {
    let mut asked = 0;
    let mut next = || {
        asked += 1;
        5
    };
    let result = square!(next());
    (result, asked)
}

fn main() {
    println!("{:?}", calls());
}
```
```solution
macro_rules! square {
    ($x:expr) => {{
        let value = $x;
        value * value
    }};
}

/// Squares the next number, and says how many times it asked for one.
fn calls() -> (i32, i32) {
    let mut asked = 0;
    let mut next = || {
        asked += 1;
        5
    };
    let result = square!(next());
    (result, asked)
}

fn main() {
    println!("{:?}", calls());
}
```
```check
runs it once: calls() => (25, 1)
still squares: square!(2 + 1) => 9
works for decimals: square!(1.5) => 2.25
```

# Exercise: A map in one line

Write `map!`, so you can create a `HashMap` like this: `map! { "rice" => 900, "salt" => 100 }`. It should accept a comma at the end, and an empty `map! {}`.

hint: The pattern: `($($key:expr => $value:expr),* $(,)?)`
hint: Start with `HashMap::new()`, then `$( m.insert($key, $value); )*`. In the empty case nothing is inserted, so put `#[allow(unused_mut)]` above the `let mut` to avoid a warning.

```start broken
use std::collections::HashMap;

// write map! here

fn main() {
    let prices: HashMap<&str, u32> = map! { "rice" => 900, "salt" => 100 };
    println!("{}", prices["rice"]);
}
```
```solution
use std::collections::HashMap;

macro_rules! map {
    ($($key:expr => $value:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut m = HashMap::new();
        $( m.insert($key, $value); )*
        m
    }};
}

fn main() {
    let prices: HashMap<&str, u32> = map! { "rice" => 900, "salt" => 100 };
    println!("{}", prices["rice"]);
}
```
```check
stores the values: (map! { "rice" => 900, "salt" => 100 })["salt"] => 100
a comma at the end is fine: (map! { 1 => 'a', 2 => 'b', }).len() => 2
can be empty: { let m: HashMap<i32, i32> = map! {}; m.len() } => 0
```

# Exercise: Write your structs for you

`record!` should create a struct with `Debug`, `Clone` and `PartialEq`, a `new` function that takes every field in order, and `FIELDS`, a list of the field names as text.

hint: The pattern: `($name:ident { $($field:ident : $type:ty),* $(,)? })`
hint: The struct: `struct $name { $($field: $type),* }`. And `new`: `fn new($($field: $type),*) -> Self { Self { $($field),* } }`
hint: `stringify!($field)` turns a name into text: `const FIELDS: &'static [&'static str] = &[$(stringify!($field)),*];`

```start broken
// write record! here

record!(Person { name: String, age: u32 });
record!(Point { x: i32, y: i32, });

fn main() {
    println!("{:?}", Person::new("Ada".to_string(), 36));
    println!("{:?} {:?}", Point::new(1, 2), Point::FIELDS);
    println!("{:?}", Person::FIELDS);
}
```
```solution
macro_rules! record {
    ($name:ident { $($field:ident : $type:ty),* $(,)? }) => {
        #[derive(Debug, Clone, PartialEq)]
        struct $name {
            $($field: $type),*
        }

        impl $name {
            const FIELDS: &'static [&'static str] = &[$(stringify!($field)),*];

            fn new($($field: $type),*) -> Self {
                Self { $($field),* }
            }
        }
    };
}

record!(Person { name: String, age: u32 });
record!(Point { x: i32, y: i32, });

fn main() {
    println!("{:?}", Person::new("Ada".to_string(), 36));
    println!("{:?} {:?}", Point::new(1, 2), Point::FIELDS);
    println!("{:?}", Person::FIELDS);
}
```
```check
makes a struct: Point::new(1, 2).y => 2
can be compared: Point::new(1, 2) == Point::new(1, 2).clone() => true
can be printed: format!("{:?}", Person::new("Ada".to_string(), 36)) => "Person { name: \"Ada\", age: 36 }"
knows its fields: Person::FIELDS => ["name", "age"]
```
