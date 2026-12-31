# Handling errors
stage: Choices and errors
learn: Return `Result` when something can go wrong
learn: Pass errors up with `?`
learn: Make your own error type
react: There's no `throw`. A function that can fail says so in its return type, so callers can't miss it.

`Option` says there may be nothing. But when something goes wrong, people want to know why. For that there's `Result`, another plain enum:

```text
enum Result<T, E> {
    Ok(T),    it worked, and here's the value
    Err(E),   it didn't, and here's why
}
```

```rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err("can't divide by zero".to_string());
    }
    Ok(a / b)
}

fn main() {
    for (a, b) in [(9.0, 2.0), (1.0, 0.0)] {
        match divide(a, b) {
            Ok(answer) => println!("{answer}"),
            Err(why) => println!("Problem: {why}"),
        }
    }
}
```
```output
4.5
Problem: can't divide by zero
```

## Turning text into numbers

`parse` is the most common thing that fails, because text can be anything. It returns a `Result`. You say which type you want, either on the variable or with `::<i32>`.

```rust
fn main() {
    let good: Result<i32, _> = "42".parse();
    println!("{good:?}");

    println!("{:?}", "forty".parse::<i32>());
    println!("{:?}", "3.5".parse::<f64>());

    let quantity: u32 = "abc".parse().unwrap_or(1); // fall back to 1
    println!("{quantity}");
}
```
```output
Ok(42)
Err(ParseIntError { kind: InvalidDigit })
Ok(3.5)
1
```

## Passing errors up with ?

Often a function can't fix a problem and should tell its caller. Writing a `match` for each step gets long. Put `?` after a `Result`: if it's `Ok`, you get the value, and if it's `Err`, the function returns that error at once.

```rust
use std::num::ParseIntError;

fn add_texts(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let a: i32 = a.trim().parse()?;
    let b: i32 = b.trim().parse()?;
    Ok(a + b)
}

fn main() {
    println!("{:?}", add_texts("4", " 5 "));
    println!("{:?}", add_texts("4", "five"));
}
```
```output
Ok(9)
Err(ParseIntError { kind: InvalidDigit })
```

`?` only works in a function that returns a `Result` (or an `Option`). In `main` as you've written it, you'd get an error that says so.

If your function's error is a `String`, change the error on the way with `map_err`:

```rust
fn read_age(text: &str) -> Result<u32, String> {
    let age: u32 = text.parse().map_err(|_| format!("`{text}` isn't a number"))?;
    if age > 130 {
        return Err(format!("{age} is too old"));
    }
    Ok(age)
}

fn main() {
    println!("{:?}", read_age("30"));
    println!("{:?}", read_age("abc"));
    println!("{:?}", read_age("200"));
}
```
```output
Ok(30)
Err("`abc` isn't a number")
Err("200 is too old")
```

## Your own error type

Text is fine for people to read, but code can't easily tell one message from another. An enum can. Each way of failing gets a variant, and callers `match` on it.

```rust
#[derive(Debug, PartialEq)]
enum LoginError {
    UnknownUser,
    WrongPin { tries_left: u32 },
}

fn login(user: &str, pin: u32) -> Result<String, LoginError> {
    if user != "ada" {
        return Err(LoginError::UnknownUser);
    }
    if pin != 1234 {
        return Err(LoginError::WrongPin { tries_left: 2 });
    }
    Ok(format!("Welcome, {user}"))
}

fn main() {
    println!("{:?}", login("ada", 1234));
    println!("{:?}", login("bob", 1));
    if let Err(LoginError::WrongPin { tries_left }) = login("ada", 1) {
        println!("{tries_left} tries left");
    }
}
```
```output
Ok("Welcome, ada")
Err(UnknownUser)
2 tries left
```

## When to stop the program

`panic!("message")` stops the program. So does `.unwrap()` on an `Err`. `.expect("why")` is the same, but with your own message. Use them only for things that mean your code has a bug, never for bad input from a user.

```rust fails
fn main() {
    let age: u32 = "abc".parse().expect("age should be a number");
    println!("{age}");
}
```
```output
age should be a number: ParseIntError { kind: InvalidDigit }
```

> **Common mistakes.** Forgetting `Ok(...)` around the answer at the end. Using `.unwrap()` on what a user typed. Ignoring a `Result` completely, which gives you a warning, because a failure would go unnoticed.

? What does `?` do with an `Err`?
= It returns it from the current function immediately. The lines below don't run.

? `Option` or `Result` for "find a user by name"? And for "read a number the user typed"?
= `Option` for the search, because not finding one is normal and needs no reason. `Result` for the number, because the user needs to know what's wrong.

# Exercise: Parse a price

Turn text like `"₦1500"` or `" 1500 "` into a number of naira. Remove spaces around it and a `₦` at the front, if there is one. Return exactly these errors:

- `"empty"` if nothing is left
- `"not a number: abc"` if it can't be read, with the text that's left

hint: `let text = text.trim().trim_start_matches('₦');`
hint: `text.parse().map_err(|_| format!("not a number: {text}"))` is already a `Result<u32, String>`, so it can be the last line.

```start
fn parse_price(text: &str) -> Result<u32, String> {
    todo!()
}

fn main() {
    for text in ["₦1500", " 200 ", "", "abc"] {
        println!("{:?}", parse_price(text));
    }
}
```
```solution
fn parse_price(text: &str) -> Result<u32, String> {
    let text = text.trim().trim_start_matches('₦');
    if text.is_empty() {
        return Err("empty".to_string());
    }
    text.parse().map_err(|_| format!("not a number: {text}"))
}

fn main() {
    for text in ["₦1500", " 200 ", "", "abc"] {
        println!("{:?}", parse_price(text));
    }
}
```
```check
with the sign: parse_price("₦1500") => Ok(1500)
with spaces: parse_price(" 200 ") => Ok(200)
nothing there: parse_price("  ") => Err("empty".to_string())
just the sign: parse_price("₦") => Err("empty".to_string())
not a number: parse_price("abc") => Err("not a number: abc".to_string())
```

# Exercise: Add up an order

An order is text like `"100,250,50"`. Return the sum. Use `parse_price` from above, which is written for you here, and `?` so that the first bad price stops everything and becomes the answer.

hint: `for part in order.split(',')`
hint: Inside the loop: `total += parse_price(part)?;`

```start
fn parse_price(text: &str) -> Result<u32, String> {
    let text = text.trim();
    text.parse().map_err(|_| format!("not a number: {text}"))
}

fn order_total(order: &str) -> Result<u32, String> {
    todo!()
}

fn main() {
    println!("{}", parse_price("5").is_ok());
    println!("{:?}", order_total("100, 250, 50"));
    println!("{:?}", order_total("100, lots, 50"));
}
```
```solution
fn parse_price(text: &str) -> Result<u32, String> {
    let text = text.trim();
    text.parse().map_err(|_| format!("not a number: {text}"))
}

fn order_total(order: &str) -> Result<u32, String> {
    let mut total = 0;
    for part in order.split(',') {
        total += parse_price(part)?;
    }
    Ok(total)
}

fn main() {
    println!("{}", parse_price("5").is_ok());
    println!("{:?}", order_total("100, 250, 50"));
    println!("{:?}", order_total("100, lots, 50"));
}
```
```check
adds the prices: order_total("100, 250, 50") => Ok(400)
one price: order_total("75") => Ok(75)
stops at the first bad one: order_total("100, lots, many") => Err("not a number: lots".to_string())
```

# Exercise: Safe withdrawals

Use an error enum this time. Return the new balance, or the right error:

- `NothingToDo` if the amount is 0
- `OverLimit` if it's more than 100000
- `NotEnough` with how much is missing, if the balance is too small

Check them in that order.

hint: Three `if`s, each with an early `return Err(...)`, then `Ok(balance - amount)`.
hint: `Err(BankError::NotEnough { missing: amount - balance })`

```start
#[derive(Debug, PartialEq)]
enum BankError {
    NothingToDo,
    OverLimit,
    NotEnough { missing: u32 },
}

fn withdraw(balance: u32, amount: u32) -> Result<u32, BankError> {
    todo!()
}

fn main() {
    println!("{:?}", withdraw(5000, 2000));
    println!("{:?}", withdraw(5000, 8000));
    println!("{:?}", withdraw(5000, 0));
    println!("{:?}", withdraw(5000, 900000));
}
```
```solution
#[derive(Debug, PartialEq)]
enum BankError {
    NothingToDo,
    OverLimit,
    NotEnough { missing: u32 },
}

fn withdraw(balance: u32, amount: u32) -> Result<u32, BankError> {
    if amount == 0 {
        return Err(BankError::NothingToDo);
    }
    if amount > 100000 {
        return Err(BankError::OverLimit);
    }
    if amount > balance {
        return Err(BankError::NotEnough { missing: amount - balance });
    }
    Ok(balance - amount)
}

fn main() {
    println!("{:?}", withdraw(5000, 2000));
    println!("{:?}", withdraw(5000, 8000));
    println!("{:?}", withdraw(5000, 0));
    println!("{:?}", withdraw(5000, 900000));
}
```
```check
a normal withdrawal: withdraw(5000, 2000) => Ok(3000)
everything: withdraw(5000, 5000) => Ok(0)
says how much is missing: withdraw(5000, 8000) => Err(BankError::NotEnough { missing: 3000 })
zero does nothing: withdraw(5000, 0) => Err(BankError::NothingToDo)
the limit comes first: withdraw(5000, 900000) => Err(BankError::OverLimit)
```
