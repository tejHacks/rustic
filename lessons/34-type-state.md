# Making mistakes impossible
stage: Advanced
learn: Give a plain value its own type, so it can't be mixed up
learn: Check once, and trust the type afterwards
learn: Let the compiler enforce the order of steps
react: Like a component whose props make a wrong combination a type error, instead of a bug you find in the browser.

Tests find mistakes that happened. Good types stop them from being written. This lesson is less about new syntax and more about a way of thinking that experienced Rust programmers use every day.

## Names for numbers: newtypes

What's wrong with this call? `pay(500, 12)`. Is 500 the amount or the customer? Both are `u32`, so the compiler can't help. A struct with one unnamed field gives each its own type:

```rust fails
struct Naira(u32);
struct CustomerId(u32);

fn pay(customer: CustomerId, amount: Naira) {
    println!("customer {} pays {}", customer.0, amount.0);
}

fn main() {
    pay(Naira(500), CustomerId(12));
}
```
```output
error[E0308]: arguments to this function are incorrect
```

Swapped by accident, and it doesn't compile. This is called a newtype. It costs nothing: in memory it's still just the number. NASA once lost a spacecraft because one team used metric units and the other didn't. That's this mistake.

## Check once: parse, don't validate

Say an email must contain an `@`. You could check it wherever you use it, and forget one place. Instead, make a type that can only be created by passing the check. Whoever has an `Email` knows it's fine.

```rust
mod account {
    #[derive(Debug)]
    pub struct Email(String); // the field is private

    impl Email {
        /// The only way to get an Email.
        pub fn parse(text: &str) -> Result<Email, String> {
            match text.split_once('@') {
                Some((name, domain)) if !name.is_empty() && domain.contains('.') => Ok(Email(text.to_lowercase())),
                _ => Err(format!("`{text}` isn't an email")),
            }
        }
        pub fn as_str(&self) -> &str {
            &self.0
        }
    }
}

use account::Email;

fn send_welcome(to: &Email) {
    // no check needed here, or anywhere else
    println!("Welcome mail to {}", to.as_str());
}

fn main() {
    println!("{:?}", Email::parse("nope"));
    if let Ok(email) = Email::parse("Ada@Example.com") {
        send_welcome(&email);
    }
}
```
```output
Err("`nope` isn't an email")
Welcome mail to ada@example.com
```

## Make bad combinations impossible

This struct allows nonsense: `Connection { online: false, since: Some(5), error: None }`. Three fields give many combinations, and only a few mean anything. An enum lists exactly those that do:

```rust
#[derive(Debug)]
enum Connection {
    Offline,
    Online { since: u32 },
    Failed { reason: String },
}

fn main() {
    for c in [Connection::Offline, Connection::Online { since: 5 }, Connection::Failed { reason: "no signal".into() }] {
        match c {
            Connection::Online { since } => println!("online since {since}"),
            Connection::Failed { reason } => println!("failed: {reason}"),
            Connection::Offline => println!("offline"),
        }
    }
}
```
```output
offline
online since 5
failed: no signal
```

## Steps in the right order: type state

Some things must happen in order. You can't post a parcel before you put an address on it. Give each stage its own type, and only offer the steps that make sense there. Each step takes `self`, so the old stage is gone.

```rust
use std::marker::PhantomData;

struct Open; // a stage: no data, just a label
struct Sealed;

struct Parcel<Stage> {
    items: Vec<String>,
    stage: PhantomData<Stage>,
}

impl Parcel<Open> {
    fn new() -> Self {
        Parcel { items: vec![], stage: PhantomData }
    }
    fn add(mut self, item: &str) -> Self {
        self.items.push(item.to_string());
        self
    }
    fn seal(self) -> Parcel<Sealed> {
        Parcel { items: self.items, stage: PhantomData }
    }
}

impl Parcel<Sealed> {
    fn send(self) -> String {
        format!("sent {}", self.items.join(" and "))
    }
}

fn main() {
    println!("{}", Parcel::new().add("shoes").add("a book").seal().send());
    // Parcel::new().send(); // error: no method `send` on Parcel<Open>
}
```
```output
sent shoes and a book
```

`PhantomData<Stage>` takes no memory. It's there because Rust wants every type parameter to be used somewhere.

> **Common mistakes.** Doing this everywhere. A newtype for each number makes code heavy. Use these ideas where a mix-up would really hurt: money, permissions, units, and steps that must happen in order.

? How can a function be sure that an `Email` is valid without checking?
= The field is private and `parse` is the only way to make one. A bad `Email` can't exist.

? Why does `seal` take `self` and not `&mut self`?
= The open parcel must be gone afterwards. Because it's moved, nobody can add things to it once it's sealed.

# Exercise: Celsius is not Fahrenheit

Make two newtypes, `Celsius(f64)` and `Fahrenheit(f64)`, and convert between them with the standard `From` trait. If you implement `From`, you get `.into()` for free. Then `is_fever` should only accept `Celsius`, and be true from 38.0 up.

hint: `impl From<Celsius> for Fahrenheit { fn from(c: Celsius) -> Self { Fahrenheit(c.0 * 9.0 / 5.0 + 32.0) } }`
hint: Both need `#[derive(Debug, Clone, Copy, PartialEq)]`.

```start broken
// write Celsius, Fahrenheit, both conversions and is_fever here

fn main() {
    let body = Fahrenheit(102.2);
    println!("{:?} {}", Celsius::from(body), is_fever(body.into()));
    println!("{:?}", Fahrenheit::from(Celsius(100.0)));
}
```
```solution
#[derive(Debug, Clone, Copy, PartialEq)]
struct Celsius(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Self {
        Celsius((f.0 - 32.0) * 5.0 / 9.0)
    }
}

fn is_fever(body: Celsius) -> bool {
    body.0 >= 38.0
}

fn main() {
    let body = Fahrenheit(102.2);
    println!("{:?} {}", Celsius::from(body), is_fever(body.into()));
    println!("{:?}", Fahrenheit::from(Celsius(100.0)));
}
```
```check
to Fahrenheit: Fahrenheit::from(Celsius(100.0)) => Fahrenheit(212.0)
to Celsius: Celsius::from(Fahrenheit(32.0)) => Celsius(0.0)
a fever: (is_fever(Celsius(38.0)), is_fever(Celsius(36.6))) => (true, false)
into works too: is_fever(Fahrenheit(98.6).into()) => false
```

# Exercise: A percentage you can trust

Make a type that can only hold 0 to 100. `Percent::new` returns `None` for anything else. `of` takes that percentage of an amount, and `rest` gives what's left up to 100. Neither needs to check anything, and `rest` can never go below zero.

hint: `(value <= 100).then_some(Percent(value))` gives an `Option`.
hint: `of`: `amount * self.0 as u64 / 100`. `rest`: `Percent(100 - self.0)`.

```start
mod safe {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Percent(u8);

    impl Percent {
        pub fn new(value: u8) -> Option<Percent> {
            todo!()
        }

        pub fn of(self, amount: u64) -> u64 {
            todo!()
        }

        pub fn rest(self) -> Percent {
            todo!()
        }
    }
}

use safe::Percent;

fn main() {
    println!("{:?}", Percent::new(120));
    if let Some(discount) = Percent::new(15) {
        println!("{} off, pay {}", discount.of(2000), discount.rest().of(2000));
    }
}
```
```solution
mod safe {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Percent(u8);

    impl Percent {
        pub fn new(value: u8) -> Option<Percent> {
            (value <= 100).then_some(Percent(value))
        }

        pub fn of(self, amount: u64) -> u64 {
            amount * self.0 as u64 / 100
        }

        pub fn rest(self) -> Percent {
            Percent(100 - self.0)
        }
    }
}

use safe::Percent;

fn main() {
    println!("{:?}", Percent::new(120));
    if let Some(discount) = Percent::new(15) {
        println!("{} off, pay {}", discount.of(2000), discount.rest().of(2000));
    }
}
```
```check
refuses too much: Percent::new(101) => None
the limits are fine: (Percent::new(0).is_some(), Percent::new(100).is_some()) => (true, true)
takes a part: Percent::new(15).unwrap().of(2000) => 300
gives the rest: Percent::new(15).unwrap().rest() => Percent::new(85).unwrap()
the rest of everything is nothing: Percent::new(100).unwrap().rest().of(500) => 0
```

# Exercise: An order that can't skip steps

An order goes from `Draft` to `Paid` to `Shipped`. Each stage is a separate type holding only what it needs. Write the steps so the wrong order doesn't compile:

- `Draft::new()`, `draft.add(price)`, which returns the draft, and `draft.pay()`, which gives a `Paid` with the total, or `Err("nothing to pay")` when the total is 0
- `paid.ship(code)`, which gives a `Shipped`
- `shipped.track()`, which returns text such as `"GIG-7: 1500 paid"`

hint: Three structs: `Draft { total: u32 }`, `Paid { total: u32 }`, `Shipped { total: u32, code: String }`. All steps except `track` take `self`.
hint: `fn add(mut self, price: u32) -> Self { self.total += price; self }`

```start broken
// write Draft, Paid and Shipped here

fn main() -> Result<(), &'static str> {
    let order = Draft::new().add(1000).add(500);
    let shipped = order.pay()?.ship("GIG-7");
    println!("{}", shipped.track());
    Ok(())
}
```
```solution
struct Draft {
    total: u32,
}

struct Paid {
    total: u32,
}

struct Shipped {
    total: u32,
    code: String,
}

impl Draft {
    fn new() -> Self {
        Draft { total: 0 }
    }
    fn add(mut self, price: u32) -> Self {
        self.total += price;
        self
    }
    fn pay(self) -> Result<Paid, &'static str> {
        if self.total == 0 { Err("nothing to pay") } else { Ok(Paid { total: self.total }) }
    }
}

impl Paid {
    fn ship(self, code: &str) -> Shipped {
        Shipped { total: self.total, code: code.to_string() }
    }
}

impl Shipped {
    fn track(&self) -> String {
        format!("{}: {} paid", self.code, self.total)
    }
}

fn main() -> Result<(), &'static str> {
    let order = Draft::new().add(1000).add(500);
    let shipped = order.pay()?.ship("GIG-7");
    println!("{}", shipped.track());
    Ok(())
}
```
```check
adds up the prices: Draft::new().add(1000).add(500).pay().ok().unwrap().total => 1500
won't pay for nothing: Draft::new().pay().err() => Some("nothing to pay")
all the way through: Draft::new().add(1500).pay().ok().unwrap().ship("GIG-7").track() => "GIG-7: 1500 paid"
```
