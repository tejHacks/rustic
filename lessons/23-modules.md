# Modules
stage: Bigger programs
learn: Group code into modules
learn: Decide what the rest of the program may use
learn: Lay a project out in files
react: Like ES modules, but everything is private until you write `pub`. That's the opposite of forgetting to hide something.

A program of a thousand lines in one place is hard to find your way around. Modules split it into named parts, each with its own job. You've used modules from the standard library already: `std::collections::HashMap` is `HashMap`, in the module `collections`, in the library `std`.

```rust
mod shop {
    pub fn total(prices: &[u32]) -> u32 {
        prices.iter().sum::<u32>() + delivery()
    }

    fn delivery() -> u32 {
        500 // private: only code in this module can call it
    }
}

fn main() {
    println!("{}", shop::total(&[1000, 2000]));
}
```
```output
3500
```

## Private unless you say pub

Things in a module are hidden from the outside. `pub` opens them, one by one. If `main` tried to call `delivery`:

```rust fails
mod shop {
    fn delivery() -> u32 {
        500
    }
}

fn main() {
    println!("{}", shop::delivery());
}
```
```output
error[E0603]: function `delivery` is private
```

Hiding is useful. Nobody else can depend on `delivery`, so you're free to change or remove it later.

## Protecting data

Struct fields are private too, even when the struct is `pub`. Now the only way to change the balance is through your methods, so your rules always hold. No code anywhere can make it wrong.

```rust
mod bank {
    pub struct Account {
        pub owner: String, // anyone may read and change this
        balance: u32,      // only this module may
    }

    impl Account {
        pub fn new(owner: &str) -> Self {
            Self { owner: owner.to_string(), balance: 0 }
        }
        pub fn deposit(&mut self, amount: u32) {
            self.balance += amount;
        }
        pub fn balance(&self) -> u32 {
            self.balance
        }
    }
}

use bank::Account; // now you can write Account instead of bank::Account

fn main() {
    let mut account = Account::new("Ada");
    account.deposit(500);
    println!("{} has {}", account.owner, account.balance());
}
```
```output
Ada has 500
```

Inside an `impl`, `Self` is short for the type's own name.

## Finding your way: paths

- `shop::total` starts from where you are.
- `crate::shop::total` starts from the top of your program.
- `super::something` goes up one level, to the module around this one.

```rust
const VAT: f64 = 0.075;

mod prices {
    pub mod food {
        pub fn rice() -> f64 {
            1000.0 * (1.0 + crate::VAT)
        }
    }
    pub mod drinks {
        use super::food; // a neighbour, through the parent

        pub fn combo() -> f64 {
            food::rice() + 300.0
        }
    }
}

fn main() {
    println!("{} {}", prices::food::rice(), prices::drinks::combo());
}
```
```output
1075 1375
```

## In real projects, modules are files

Here we use one editor, so modules are written with `{ }`. On your computer, `mod shop;` with a semicolon tells Rust to read the module from `shop.rs`:

```text
my-app/
  Cargo.toml        the project's name and its libraries
  src/
    main.rs         mod shop;  mod bank;  fn main() { ... }
    shop.rs         pub fn total(...) { ... }
    bank.rs         pub struct Account { ... }
```

`cargo new my-app` makes the first two for you, `cargo run` runs it, and `cargo add name` adds a library written by someone else. Libraries are called crates, and you'll find them on crates.io.

> **Common mistakes.** Making a struct `pub` and forgetting that its fields need their own `pub`. Making everything `pub` to stop the errors: ask first whether the outside should really use it.

? You see "field `balance` is private". Should you add `pub` to it?
= Usually not. The module's author is protecting it, so look for a method that does what you want.

? What does `use` do?
= It gives you a short name for something with a long path. It doesn't load or run anything.

# Exercise: Open the right doors

This doesn't compile because everything is private. Add as few `pub`s as you can so that `main` works, and keep `secret_rate` hidden.

hint: `main` uses `convert` and `Rate::name`. What are those inside?
hint: You need three: on `fn convert`, on `struct Rate`, and on the field `name`. Then `rate()` needs one as well.

```start broken
mod money {
    struct Rate {
        name: String,
        value: f64,
    }

    fn secret_rate() -> f64 {
        1500.0
    }

    fn rate() -> Rate {
        Rate { name: "dollar".to_string(), value: secret_rate() }
    }

    fn convert(dollars: f64) -> f64 {
        dollars * rate().value
    }
}

fn main() {
    println!("{} {}", money::rate().name, money::convert(2.0));
}
```
```solution
mod money {
    pub struct Rate {
        pub name: String,
        value: f64,
    }

    fn secret_rate() -> f64 {
        1500.0
    }

    pub fn rate() -> Rate {
        Rate { name: "dollar".to_string(), value: secret_rate() }
    }

    pub fn convert(dollars: f64) -> f64 {
        dollars * rate().value
    }
}

fn main() {
    println!("{} {}", money::rate().name, money::convert(2.0));
}
```
```check
converts: money::convert(2.0) => 3000.0
the name can be read: money::rate().name => "dollar"
```

# Exercise: A thermostat that can't be wrong

The temperature must always stay between 16 and 30. The field is private, so your methods are the only way in. Make them keep the promise.

- `new` starts at 20.
- `set` moves to the wanted temperature, but never past the limits. Asking for 50 gives 30.
- `get` returns it.

hint: `wanted.clamp(16, 30)` keeps a number between two limits.
hint: The struct and its methods need `pub`. The field doesn't.

```start
mod climate {
    pub struct Thermostat {
        degrees: i32,
    }

    impl Thermostat {
        pub fn new() -> Self {
            todo!()
        }
        pub fn set(&mut self, wanted: i32) {
            todo!()
        }
        pub fn get(&self) -> i32 {
            todo!()
        }
    }
}

use climate::Thermostat;

fn main() {
    let mut t = Thermostat::new();
    println!("{}", t.get());
    t.set(50);
    println!("{}", t.get());
}
```
```solution
mod climate {
    pub struct Thermostat {
        degrees: i32,
    }

    impl Thermostat {
        pub fn new() -> Self {
            Self { degrees: 20 }
        }
        pub fn set(&mut self, wanted: i32) {
            self.degrees = wanted.clamp(16, 30);
        }
        pub fn get(&self) -> i32 {
            self.degrees
        }
    }
}

use climate::Thermostat;

fn main() {
    let mut t = Thermostat::new();
    println!("{}", t.get());
    t.set(50);
    println!("{}", t.get());
}
```
```check
starts at 20: Thermostat::new().get() => 20
moves to a normal temperature: { let mut t = Thermostat::new(); t.set(24); t.get() } => 24
never above 30: { let mut t = Thermostat::new(); t.set(50); t.get() } => 30
never below 16: { let mut t = Thermostat::new(); t.set(-5); t.get() } => 16
```

# Exercise: Organise the kitchen

Write two modules from scratch:

- `recipes`, with `pub fn flour(cakes: u32) -> u32`. One cake needs 250 grams.
- `orders`, with `pub fn bags(cakes: u32) -> u32`. It uses `recipes::flour` to work out how many 1000 gram bags to buy. You can't buy part of a bag, so round up.

hint: Inside `orders`, the neighbour is `super::recipes` or `crate::recipes`.
hint: `flour.div_ceil(1000)` divides and rounds up.

```start broken
// write the two modules here

fn main() {
    println!("{}g, {} bags", recipes::flour(5), orders::bags(5));
}
```
```solution
mod recipes {
    pub fn flour(cakes: u32) -> u32 {
        cakes * 250
    }
}

mod orders {
    use super::recipes;

    pub fn bags(cakes: u32) -> u32 {
        recipes::flour(cakes).div_ceil(1000)
    }
}

fn main() {
    println!("{}g, {} bags", recipes::flour(5), orders::bags(5));
}
```
```check
flour for three cakes: recipes::flour(3) => 750
rounds up to whole bags: orders::bags(5) => 2
exactly one bag: orders::bags(4) => 1
no cakes, no bags: orders::bags(0) => 0
```
