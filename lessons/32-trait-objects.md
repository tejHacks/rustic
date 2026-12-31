# Trait objects
stage: Advanced
learn: Keep different types in one list with `dyn`
learn: Choose between `impl Trait`, `dyn Trait` and an enum
learn: Return "some kind of error" from a function
react: Like an array of components where each renders itself, and the list doesn't care which is which.

A `Vec<T>` holds one type. But a drawing has circles and squares, and an app has buttons, labels and pictures. They're different types with one thing in common: a trait. `dyn Trait` lets you treat them all the same.

```rust
trait Widget {
    fn draw(&self) -> String;
}

struct Button(String);
struct Line {
    width: usize,
}

impl Widget for Button {
    fn draw(&self) -> String {
        format!("[ {} ]", self.0)
    }
}
impl Widget for Line {
    fn draw(&self) -> String {
        "-".repeat(self.width)
    }
}

fn main() {
    let screen: Vec<Box<dyn Widget>> = vec![
        Box::new(Button("Save".to_string())),
        Box::new(Line { width: 8 }),
        Box::new(Button("Cancel".to_string())),
    ];
    for widget in &screen {
        println!("{}", widget.draw());
    }
}
```
```output
[ Save ]
--------
[ Cancel ]
```

`dyn Widget` means "some type that has the `Widget` trait, I don't know which". Different types have different sizes, so it always sits behind a pointer: `Box<dyn Widget>`, `&dyn Widget` or `Rc<dyn Widget>`.

## How it finds the right method

With generics, the compiler knows the type and calls the method directly. With `dyn`, it only finds out while running. Each `Box<dyn Widget>` carries a second address, of a small table with that type's methods.

```text
Box<dyn Widget> = [ address of the value | address of its methods ]
                          │                     │
                          ▼                     ▼
                    Button("Save")        draw = Button's draw
```

This costs a tiny bit of time per call. You'll rarely notice.

## Which one should I use?

- `impl Trait` or `<T: Trait>`: one type at a time, known when compiling. The default.
- `dyn Trait`: a mix of types in one place, or new types added by others later.
- An enum: a mix, but you know all the kinds and want `match` to check you handled them.

## Passing with &dyn

You don't always need a `Box`. To only look at something, borrow it:

```rust
use std::fmt::Display;

fn show_all(items: &[&dyn Display]) {
    for item in items {
        print!("{item} ");
    }
    println!();
}

fn main() {
    show_all(&[&5, &"five", &5.5, &'V']);
}
```
```output
5 five 5.5 V 
```

## Any kind of error

This is where you'll meet `dyn` most. A function can fail in several ways, each with its own error type. `Box<dyn Error>` accepts them all, and `?` does the boxing for you. It even works on `main`.

```rust
use std::error::Error;

fn read(text: &str) -> Result<f64, Box<dyn Error>> {
    let (whole, part) = text.split_once('/').ok_or("expected a/b")?; // from text
    let whole: f64 = whole.trim().parse()?; // a ParseFloatError
    let part: u32 = part.trim().parse()?; // a ParseIntError
    Ok(whole / part as f64)
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("{}", read("9 / 2")?);
    for bad in ["9", "x/2", "9/x"] {
        if let Err(why) = read(bad) {
            println!("{bad}: {why}");
        }
    }
    Ok(())
}
```
```output
4.5
9: expected a/b
x/2: invalid float literal
9/x: invalid digit found in string
```

Use it in programs. In a library, a clear error enum is kinder to the people who use it.

## Traits that can't be dyn

Some traits don't work with `dyn`, for example if a method returns `Self` or has its own `<T>`. The table can't hold those. `Clone` is one:

```rust fails
fn main() {
    let items: Vec<Box<dyn Clone>> = Vec::new();
    println!("{}", items.len());
}
```
```output
error[E0038]: the trait `Clone` is not dyn compatible
```

> **Common mistakes.** Writing `Vec<dyn Widget>` without a pointer, which gives "the size cannot be known". Using `dyn` for everything, as people from Java or C# often do. Try generics or an enum first.

? Can you put a `Button` and a `Line` in one `Vec<Box<dyn Widget>>`?
= Yes. That's the point of `dyn`. Both are widgets, and each knows how to draw itself.

? You have exactly three payment types and that won't change. `dyn` or enum?
= An enum. The compiler then checks that you handle all three.

# Exercise: Total area

Finish `Square` and `Circle`, then write `total_area`, which adds up a mixed list. Use 3.0 for pi to keep the numbers simple.

hint: `impl Shape for Square { fn area(&self) -> f64 { self.0 * self.0 } }`
hint: `shapes.iter().map(|s| s.area()).sum()`

```start
trait Shape {
    fn area(&self) -> f64;
}

struct Square(f64);
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        todo!()
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        todo!()
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    todo!()
}

fn main() {
    println!("{}", total_area(&[Box::new(Square(2.0)), Box::new(Circle(1.0))]));
}
```
```solution
trait Shape {
    fn area(&self) -> f64;
}

struct Square(f64);
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    println!("{}", total_area(&[Box::new(Square(2.0)), Box::new(Circle(1.0))]));
}
```
```check
a square: Square(3.0).area() => 9.0
a circle: Circle(2.0).area() => 12.0
mixed shapes: total_area(&[Box::new(Square(2.0)), Box::new(Circle(1.0))]) => 7.0
no shapes: total_area(&[]) => 0.0
```

# Exercise: Rules for a password

Each rule is a type of its own, so new ones can be added without touching `problems`. Write `MinLength` and `NeedsDigit`, then `problems`, which returns the messages of all the rules that fail.

- `MinLength(8)` fails with `"use at least 8 characters"`.
- `NeedsDigit` fails with `"add a number"`.

hint: `check` returns `Some(message)` when there's a problem and `None` when it's fine.
hint: `rules.iter().filter_map(|r| r.check(password)).collect()`. `filter_map` keeps only the `Some`s.
hint: `password.chars().any(|c| c.is_ascii_digit())`

```start
trait Rule {
    fn check(&self, password: &str) -> Option<String>;
}

struct MinLength(usize);
struct NeedsDigit;

impl Rule for MinLength {
    fn check(&self, password: &str) -> Option<String> {
        todo!()
    }
}

impl Rule for NeedsDigit {
    fn check(&self, password: &str) -> Option<String> {
        todo!()
    }
}

fn problems(password: &str, rules: &[Box<dyn Rule>]) -> Vec<String> {
    todo!()
}

fn main() {
    let rules: Vec<Box<dyn Rule>> = vec![Box::new(MinLength(8)), Box::new(NeedsDigit)];
    println!("{:?}", problems("secret", &rules));
    println!("{:?}", problems("longsecret1", &rules));
}
```
```solution
trait Rule {
    fn check(&self, password: &str) -> Option<String>;
}

struct MinLength(usize);
struct NeedsDigit;

impl Rule for MinLength {
    fn check(&self, password: &str) -> Option<String> {
        (password.chars().count() < self.0).then(|| format!("use at least {} characters", self.0))
    }
}

impl Rule for NeedsDigit {
    fn check(&self, password: &str) -> Option<String> {
        (!password.chars().any(|c| c.is_ascii_digit())).then(|| "add a number".to_string())
    }
}

fn problems(password: &str, rules: &[Box<dyn Rule>]) -> Vec<String> {
    rules.iter().filter_map(|r| r.check(password)).collect()
}

fn main() {
    let rules: Vec<Box<dyn Rule>> = vec![Box::new(MinLength(8)), Box::new(NeedsDigit)];
    println!("{:?}", problems("secret", &rules));
    println!("{:?}", problems("longsecret1", &rules));
}
```
```check
too short: MinLength(8).check("secret") => Some("use at least 8 characters".to_string())
exactly long enough: MinLength(3).check("abc") => None
no number: NeedsDigit.check("abc") => Some("add a number".to_string())
lists every problem: problems("abc", &[Box::new(MinLength(4)), Box::new(NeedsDigit)]).len() => 2
nothing wrong: problems("abcd1", &[Box::new(MinLength(4)), Box::new(NeedsDigit)]) => Vec::<String>::new()
```

# Exercise: One function, many errors

Read a line like `"rice,3,1500.50"` and return quantity times price. It can fail in three ways, each with a different error type. Return `Box<dyn Error>` so `?` works on all of them.

- Not exactly three parts: the text `"expected name,quantity,price"`
- The quantity must be a `u32` and the price an `f64`. Let `parse` give its own errors.

hint: `let parts: Vec<&str> = line.split(',').collect();` then `let [_, quantity, price] = parts[..] else { return Err("expected name,quantity,price".into()) };`
hint: `.into()` turns text into a `Box<dyn Error>`. `?` on `parse` does the same by itself.

```start
use std::error::Error;

fn line_cost(line: &str) -> Result<f64, Box<dyn Error>> {
    todo!()
}

fn main() {
    for line in ["rice,3,1500.50", "rice,3", "rice,x,10", "rice,3,x"] {
        match line_cost(line) {
            Ok(cost) => println!("{cost}"),
            Err(why) => println!("{line}: {why}"),
        }
    }
}
```
```solution
use std::error::Error;

fn line_cost(line: &str) -> Result<f64, Box<dyn Error>> {
    let parts: Vec<&str> = line.split(',').collect();
    let [_, quantity, price] = parts[..] else {
        return Err("expected name,quantity,price".into());
    };
    let quantity: u32 = quantity.trim().parse()?;
    let price: f64 = price.trim().parse()?;
    Ok(quantity as f64 * price)
}

fn main() {
    for line in ["rice,3,1500.50", "rice,3", "rice,x,10", "rice,3,x"] {
        match line_cost(line) {
            Ok(cost) => println!("{cost}"),
            Err(why) => println!("{line}: {why}"),
        }
    }
}
```
```check
works it out: line_cost("rice,3,1500.50").unwrap() => 4501.5
too few parts: line_cost("rice,3").unwrap_err().to_string() => "expected name,quantity,price"
a bad quantity: line_cost("rice,x,10").unwrap_err().to_string() => "invalid digit found in string"
a bad price: line_cost("rice,3,x").unwrap_err().to_string() => "invalid float literal"
```
