# Structs and methods
stage: Owning data
learn: Group related values in your own type
learn: Add behaviour with methods
learn: Choose between `&self`, `&mut self` and `self`
react: A struct is like a TypeScript `type` for your props, plus the functions that work on it, kept together.

A person has a name, an age and a city. You could keep three separate variables, but they belong together, and passing three around gets messy. A struct groups them into one type of your own.

```rust
struct Person {
    name: String,
    age: u32,
    city: String,
}

fn main() {
    let ada = Person {
        name: String::from("Ada"),
        age: 36,
        city: String::from("Abuja"),
    };
    println!("{} is {} and lives in {}", ada.name, ada.age, ada.city);
}
```
```output
Ada is 36 and lives in Abuja
```

`struct Person { ... }` describes the shape. `Person { name: ..., }` makes one. The values inside are called fields, and you reach them with a dot. You must give every field a value, so there's never a half-made person.

## Methods

Functions that belong to a type go in an `impl` block. If the first parameter is `self`, it's a method, and you call it with a dot.

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    /// Makes one. No `self`, because there isn't a rectangle yet.
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn grow(&mut self, by: u32) {
        self.width += by;
        self.height += by;
    }
}

fn main() {
    let mut r = Rectangle::new(3, 4);
    println!("{}", r.area());
    r.grow(1);
    println!("{}", r.area());
}
```
```output
12
20
```

- `new` has no `self`, so you call it with `::` on the type: `Rectangle::new(3, 4)`. It's just a common name, not a special word.
- `Rectangle { width, height }` is short for `width: width, height: height`.
- `self` is the thing before the dot. In `r.area()`, `self` is `r`.

## Three kinds of self

This is borrowing again, applied to methods.

- `&self` looks at the value. Most methods.
- `&mut self` changes it. You can only call it on a `mut` variable.
- `self` takes it. You can't use the value afterwards.

## Printing and comparing your type

Rust doesn't know how to print your struct until you tell it. `#[derive(...)]` asks the compiler to write the usual code for you.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = Point { x: 5, ..a.clone() }; // the rest comes from a

    println!("{a:?}"); // Debug lets you print with {:?}
    println!("{}", a == b); // PartialEq lets you compare
    println!("{b:?}");
}
```
```output
Point { x: 1, y: 2 }
false
Point { x: 5, y: 2 }
```

Forget `Debug` and you'll meet this error a lot. The message tells you what to add:

```rust fails
struct Point {
    x: i32,
}

fn main() {
    println!("{:?}", Point { x: 1 });
}
```
```output
error[E0277]: `Point` doesn't implement `Debug`
```

> **Common mistakes.** Forgetting `self.` inside a method: `width` alone doesn't exist, `self.width` does. Calling a `&mut self` method on a variable that isn't `mut`.

? Why does `Rectangle::new` use `::` but `r.area()` use a dot?
= `new` belongs to the type and has no `self`. `area` works on one particular rectangle, `r`.

? A method called `print_summary` only reads the fields. Which `self`?
= `&self`. It just looks.

# Exercise: A bank account

Finish the account. `new` starts with a balance of 0. `deposit` adds money. `withdraw` takes money out and returns `true`, or returns `false` and changes nothing when there isn't enough.

hint: In `new`, the last line is `Account { owner: owner.to_string(), balance: 0 }`.
hint: Inside methods, use `self.balance`.

```start
#[derive(Debug)]
struct Account {
    owner: String,
    balance: u32,
}

impl Account {
    fn new(owner: &str) -> Account {
        todo!()
    }

    fn deposit(&mut self, amount: u32) {
        todo!()
    }

    fn withdraw(&mut self, amount: u32) -> bool {
        todo!()
    }
}

fn main() {
    let mut account = Account::new("Ife");
    account.deposit(5000);
    println!("{}", account.withdraw(1200));
    println!("{} has {}", account.owner, account.balance);
}
```
```solution
#[derive(Debug)]
struct Account {
    owner: String,
    balance: u32,
}

impl Account {
    fn new(owner: &str) -> Account {
        Account { owner: owner.to_string(), balance: 0 }
    }

    fn deposit(&mut self, amount: u32) {
        self.balance += amount;
    }

    fn withdraw(&mut self, amount: u32) -> bool {
        if amount > self.balance {
            return false;
        }
        self.balance -= amount;
        true
    }
}

fn main() {
    let mut account = Account::new("Ife");
    account.deposit(5000);
    println!("{}", account.withdraw(1200));
    println!("{} has {}", account.owner, account.balance);
}
```
```check
starts empty: { let a = Account::new("Ife"); (a.owner, a.balance) } => (String::from("Ife"), 0)
deposits add up: { let mut a = Account::new("x"); a.deposit(300); a.deposit(200); a.balance } => 500
withdraws: { let mut a = Account::new("x"); a.deposit(300); (a.withdraw(100), a.balance) } => (true, 200)
won't go below zero: { let mut a = Account::new("x"); a.deposit(50); (a.withdraw(100), a.balance) } => (false, 50)
```

# Exercise: Compare two phones

`value` is battery hours per 10000 naira: `battery_hours * 10000.0 / price`. `is_better_than` says whether this phone has a higher `value` than another one. The other phone is only borrowed.

Then use `value` inside `is_better_than`. Methods can call each other.

hint: `self.battery_hours * 10000.0 / self.price`
hint: `self.value() > other.value()`

```start
struct Phone {
    price: f64,
    battery_hours: f64,
}

impl Phone {
    fn value(&self) -> f64 {
        todo!()
    }

    fn is_better_than(&self, other: &Phone) -> bool {
        todo!()
    }
}

fn main() {
    let cheap = Phone { price: 100000.0, battery_hours: 20.0 };
    let fancy = Phone { price: 800000.0, battery_hours: 24.0 };
    println!("{} {}", cheap.value(), fancy.value());
    println!("{}", cheap.is_better_than(&fancy));
}
```
```solution
struct Phone {
    price: f64,
    battery_hours: f64,
}

impl Phone {
    fn value(&self) -> f64 {
        self.battery_hours * 10000.0 / self.price
    }

    fn is_better_than(&self, other: &Phone) -> bool {
        self.value() > other.value()
    }
}

fn main() {
    let cheap = Phone { price: 100000.0, battery_hours: 20.0 };
    let fancy = Phone { price: 800000.0, battery_hours: 24.0 };
    println!("{} {}", cheap.value(), fancy.value());
    println!("{}", cheap.is_better_than(&fancy));
}
```
```check
works out the value: Phone { price: 100000.0, battery_hours: 20.0 }.value() => 2.0
the cheap one wins: Phone { price: 50000.0, battery_hours: 20.0 }.is_better_than(&Phone { price: 90000.0, battery_hours: 20.0 }) => true
the dear one loses: Phone { price: 90000.0, battery_hours: 20.0 }.is_better_than(&Phone { price: 50000.0, battery_hours: 20.0 }) => false
```

# Exercise: Design your own struct

This time there's no shape to fill in. Make a `Counter` with one field, `count`, a `u32`. Give it:

- `Counter::new()`, which starts at 0
- `add(&mut self)`, which adds 1
- `reset(&mut self)`, which goes back to 0
- `finish(self) -> u32`, which uses the counter up and returns the count

hint: Start with `struct Counter { count: u32 }`, then `impl Counter { ... }`.
hint: `fn finish(self) -> u32 { self.count }`. Taking `self` means nobody can use the counter afterwards.

```start broken
// write Counter here

fn main() {
    let mut taps = Counter::new();
    taps.add();
    taps.reset();
    taps.add();
    taps.add();
    println!("{}", taps.finish());
}
```
```solution
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }

    fn add(&mut self) {
        self.count += 1;
    }

    fn reset(&mut self) {
        self.count = 0;
    }

    fn finish(self) -> u32 {
        self.count
    }
}

fn main() {
    let mut taps = Counter::new();
    taps.add();
    taps.reset();
    taps.add();
    taps.add();
    println!("{}", taps.finish());
}
```
```check
starts at zero: Counter::new().count => 0
counts up: { let mut c = Counter::new(); c.add(); c.add(); c.count } => 2
resets: { let mut c = Counter::new(); c.add(); c.reset(); c.count } => 0
gives the final count: { let mut c = Counter::new(); c.add(); c.finish() } => 1
```
