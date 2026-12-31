# Traits
stage: Reusable code
learn: Describe what types have in common with a trait
learn: Add standard behaviour such as `Display` to your own types
learn: Write functions that accept anything with a certain ability
react: Like a TypeScript interface, but you can add it to types you didn't write, even `i32`.

A dog, a phone and a baby have little in common, but all of them can make a noise. A trait describes an ability like that. It lists methods, and any type can promise to have them.

```rust
trait Speak {
    fn name(&self) -> String; // each type must write this

    fn speak(&self) -> String {
        format!("{} says hello", self.name()) // a default they can keep
    }
}

struct Dog;
struct Person {
    first: String,
}

impl Speak for Dog {
    fn name(&self) -> String {
        "The dog".to_string()
    }
    fn speak(&self) -> String {
        "Woof!".to_string() // replaces the default
    }
}

impl Speak for Person {
    fn name(&self) -> String {
        self.first.clone()
    }
}

fn main() {
    println!("{}", Dog.speak());
    println!("{}", Person { first: "Funmi".to_string() }.speak());
    println!("{}", Dog.name());
}
```
```output
Woof!
Funmi says hello
The dog
```

You met traits in the last lesson under another name. The bounds `Display`, `PartialOrd` and `Clone` are all traits.

## Accepting anything with the ability

`impl Trait` as a parameter type means "anything that has this trait". It's a shorter way to write a generic with a bound.

```rust
trait Price {
    fn price(&self) -> u32;
}

struct Book;
struct Phone {
    storage: u32,
}

impl Price for Book {
    fn price(&self) -> u32 {
        4500
    }
}
impl Price for Phone {
    fn price(&self) -> u32 {
        100_000 + self.storage * 500 // _ makes big numbers easier to read
    }
}

fn with_vat(item: &impl Price) -> f64 {
    item.price() as f64 * 1.075
}

fn main() {
    println!("{:.0}", with_vat(&Book));
    println!("{:.0}", with_vat(&Phone { storage: 128 }));
}
```
```output
4838
176300
```

## Making println! work with your type

`{}` uses the `Display` trait. Rust can't guess how your type should look to people, so you write it. The pattern is always the same: `write!` works like `println!`, but into `f`.

```rust
use std::fmt;

struct Money {
    kobo: u64,
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "₦{}.{:02}", self.kobo / 100, self.kobo % 100)
    }
}

fn main() {
    let price = Money { kobo: 150_005 };
    println!("It costs {price}");
    let text = price.to_string(); // you get this for free
    println!("{}", text.len());
}
```
```output
It costs ₦1500.05
10
```

## Making + work with your type

Operators are traits as well. `a + b` calls `add` from the `Add` trait.

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point; // what you get when you add two

    fn add(self, other: Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

fn main() {
    println!("{:?}", Point { x: 1, y: 2 } + Point { x: 10, y: 20 });
}
```
```output
Point { x: 11, y: 22 }
```

> **Common mistakes.** Leaving out one of the required methods, which gives "missing in implementation". Also, trying to add someone else's trait to someone else's type, such as `Display` for `Vec`. Either the trait or the type must be yours.

? What's the difference between `derive(Debug)` and `impl Display`?
= `Debug` is for you, the programmer, so the compiler can write it. `Display` is for the people using your program, so you decide how it looks.

? A trait has 3 methods and 2 have a default. How many must a new type write?
= One. It gets the other two for free, and can replace them if it wants.

# Exercise: Display a clock time

Make `Time` print as hours and minutes with two digits each, so 9 hours and 5 minutes is `09:05`.

hint: Follow the `Money` example. `{:02}` pads a number with zeros to two digits.
hint: `write!(f, "{:02}:{:02}", self.hour, self.minute)`

```start
use std::fmt;

struct Time {
    hour: u32,
    minute: u32,
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

fn main() {
    println!("The bus leaves at {}", Time { hour: 9, minute: 5 });
}
```
```solution
use std::fmt;

struct Time {
    hour: u32,
    minute: u32,
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

fn main() {
    println!("The bus leaves at {}", Time { hour: 9, minute: 5 });
}
```
```check
adds the zeros: Time { hour: 9, minute: 5 }.to_string() => "09:05"
no zeros needed: Time { hour: 18, minute: 30 }.to_string() => "18:30"
works inside text: format!("at {}", Time { hour: 0, minute: 0 }) => "at 00:00"
```

# Exercise: Workers and pay

Two kinds of worker are paid differently. Implement `Worker` for both, and write `yearly`, which works for any worker.

- An `Employee` earns their `salary` every month.
- A `Contractor` earns `rate` times `hours` every month.
- `yearly` is twelve months.

hint: `impl Worker for Employee { fn monthly_pay(&self) -> u32 { self.salary } }`
hint: `fn yearly(worker: &impl Worker) -> u32 { worker.monthly_pay() * 12 }`

```start broken
trait Worker {
    fn monthly_pay(&self) -> u32;
}

struct Employee {
    salary: u32,
}

struct Contractor {
    rate: u32,
    hours: u32,
}

// implement Worker for both, then write yearly

fn main() {
    println!("{}", yearly(&Employee { salary: 300_000 }));
    println!("{}", yearly(&Contractor { rate: 5_000, hours: 80 }));
}
```
```solution
trait Worker {
    fn monthly_pay(&self) -> u32;
}

struct Employee {
    salary: u32,
}

struct Contractor {
    rate: u32,
    hours: u32,
}

impl Worker for Employee {
    fn monthly_pay(&self) -> u32 {
        self.salary
    }
}

impl Worker for Contractor {
    fn monthly_pay(&self) -> u32 {
        self.rate * self.hours
    }
}

fn yearly(worker: &impl Worker) -> u32 {
    worker.monthly_pay() * 12
}

fn main() {
    println!("{}", yearly(&Employee { salary: 300_000 }));
    println!("{}", yearly(&Contractor { rate: 5_000, hours: 80 }));
}
```
```check
an employee's month: Employee { salary: 1000 }.monthly_pay() => 1000
a contractor's month: Contractor { rate: 50, hours: 10 }.monthly_pay() => 500
an employee's year: yearly(&Employee { salary: 1000 }) => 12000
a contractor's year: yearly(&Contractor { rate: 50, hours: 10 }) => 6000
```

# Exercise: Teach an old type a new trick

You can add your trait to types that already exist. Make `is_blank` and `shorten` work directly on `str`, so people can write `"  ".is_blank()`.

- `is_blank` is true for text with nothing but spaces.
- `shorten(max)` keeps at most `max` characters. If it cuts anything, it adds `...`.

Count characters, not bytes, so it works with any language.

hint: `self.trim().is_empty()`
hint: `self.chars().count()` is the length, and `self.chars().take(max).collect::<String>()` is the first part.

```start
trait TextTools {
    fn is_blank(&self) -> bool;
    fn shorten(&self, max: usize) -> String;
}

impl TextTools for str {
    fn is_blank(&self) -> bool {
        todo!()
    }

    fn shorten(&self, max: usize) -> String {
        todo!()
    }
}

fn main() {
    println!("{}", "   ".is_blank());
    println!("{}", "Good morning Lagos".shorten(12));
}
```
```solution
trait TextTools {
    fn is_blank(&self) -> bool;
    fn shorten(&self, max: usize) -> String;
}

impl TextTools for str {
    fn is_blank(&self) -> bool {
        self.trim().is_empty()
    }

    fn shorten(&self, max: usize) -> String {
        if self.chars().count() <= max {
            return self.to_string();
        }
        format!("{}...", self.chars().take(max).collect::<String>())
    }
}

fn main() {
    println!("{}", "   ".is_blank());
    println!("{}", "Good morning Lagos".shorten(12));
}
```
```check
spaces are blank: ("  ".is_blank(), "".is_blank()) => (true, true)
words aren't: " a ".is_blank() => false
cuts long text: "Good morning Lagos".shorten(12) => "Good morning..."
leaves short text: "Hi".shorten(5) => "Hi"
counts characters: "ẹkọ dára".shorten(3) => "ẹkọ..."
```
