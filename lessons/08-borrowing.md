# Borrowing
stage: Owning data
learn: Let a function use a value without taking it, with `&`
learn: Let a function change a value, with `&mut`
learn: Know the one rule about borrowing, and why it exists
react: `&` is a read-only prop. `&mut` is like handing over the setter, except that only one place can hold it at a time.

In the last lesson, passing a `String` to a function gave it away. That's often too much. If a friend wants to read your book, you lend it. They look at it and it's still yours.

In Rust you lend with `&`. It makes a reference: a way to reach a value without owning it. Using one is called borrowing.

```rust
fn length(text: &String) -> usize {
    text.len()
} // `text` only borrowed it, so nothing is cleaned up

fn main() {
    let name = String::from("Ngozi");
    println!("{} letters", length(&name));
    println!("{name} is still mine");
}
```
```output
5 letters
Ngozi is still mine
```

You need the `&` in two places: in the parameter's type (`&String`), and where you call the function (`&name`). The second makes the lending visible to anyone reading `main`.

## Lending something to be changed

A plain `&` is for looking only. To let a function change the value, lend it with `&mut`. The variable itself must be `mut` too.

```rust
fn add_item(list: &mut String, item: &str) {
    list.push_str(item);
    list.push_str("; ");
}

fn main() {
    let mut shopping = String::new();
    add_item(&mut shopping, "bread");
    add_item(&mut shopping, "milk");
    println!("{shopping}");
}
```
```output
bread; milk; 
```

For a number behind a `&mut`, write `*` to reach the number itself. `*` means "the value this points to".

```rust
fn add_bonus(score: &mut i32) {
    *score += 10;
}

fn main() {
    let mut score = 50;
    add_bonus(&mut score);
    add_bonus(&mut score);
    println!("{score}");
}
```
```output
70
```

## The rule

At any moment, you can have either:

- any number of `&` references, or
- exactly one `&mut` reference.

Never both. Many can read, or one can write. Here is what it stops:

```rust fails
fn main() {
    let mut numbers = vec![1, 2, 3];
    let first = &numbers[0];
    numbers.push(4);
    println!("{first}");
}
```
```output
error[E0502]: cannot borrow `numbers` as mutable because it is also borrowed as immutable
```

`vec![...]` makes a list that can grow. When it runs out of room, `push` moves the whole list to a bigger place in memory. Then `first` would point at the old place, where there's nothing any more. In C this is a crash or a security hole. In Rust it doesn't compile.

A borrow ends at its last use, not at the closing brace. So changing the order is often enough:

```rust
fn main() {
    let mut numbers = vec![1, 2, 3];
    let first = &numbers[0];
    println!("{first}"); // last use of the borrow
    numbers.push(4); // so this is fine now
    println!("{numbers:?}");
}
```
```output
1
[1, 2, 3, 4]
```

## Which one should a function ask for?

- `&T` when it only needs to look. Start here.
- `&mut T` when it needs to change the caller's value.
- `T` when it needs to keep the value, or use it up.

You'll also see `&str` instead of `&String`, and `&[i32]` instead of `&Vec<i32>`. They accept more kinds of input, and the next lesson explains them.

> **Common mistakes.** Forgetting the `&` when calling: `length(name)` gives "expected `&String`, found `String`". Forgetting `*` when changing a number: `score += 10` doesn't work on a `&mut i32`, `*score += 10` does.

? Can two functions hold a `&` to the same value at the same time?
= Yes. Any number can read at once, because nobody is changing it.

? Why does `add_item` need `&mut String` and not `String`?
= With `String` it would take the list away, and `main` couldn't use it afterwards. With `&mut` it changes the list in place and `main` still owns it.

# Exercise: Look, don't take

`main` uses `message` after calling `count_a`, so `count_a` mustn't take it. Change the parameter to a reference, change the call to match, and count how many times the letter `'a'` appears.

`text.chars()` goes through the characters, so you can write `for c in text.chars()`.

hint: The parameter becomes `text: &String`, and the call becomes `count_a(&message)`.
hint: Keep a `mut` counter and add 1 when `c == 'a'`.

```start broken
fn count_a(text: String) -> u32 {
    0
}

fn main() {
    let message = String::from("banana bread");
    println!("{}", count_a(message));
    println!("{message}");
}
```
```solution
fn count_a(text: &String) -> u32 {
    let mut count = 0;
    for c in text.chars() {
        if c == 'a' {
            count += 1;
        }
    }
    count
}

fn main() {
    let message = String::from("banana bread");
    println!("{}", count_a(&message));
    println!("{message}");
}
```
```check
counts them all: count_a(&String::from("banana bread")) => 4
none at all: count_a(&String::from("hello")) => 0
empty text: count_a(&String::new()) => 0
```

# Exercise: Withdraw money

Take `amount` out of the balance, but only if there's enough. Return `true` if it worked. If there isn't enough, leave the balance alone and return `false`.

hint: The balance is behind a `&mut`, so read and change it with `*balance`.
hint: `if amount > *balance { return false; }`

```start
fn withdraw(balance: &mut u32, amount: u32) -> bool {
    todo!()
}

fn main() {
    let mut balance = 5000;
    println!("{}", withdraw(&mut balance, 2000));
    println!("{}", withdraw(&mut balance, 9000));
    println!("left: {balance}");
}
```
```solution
fn withdraw(balance: &mut u32, amount: u32) -> bool {
    if amount > *balance {
        return false;
    }
    *balance -= amount;
    true
}

fn main() {
    let mut balance = 5000;
    println!("{}", withdraw(&mut balance, 2000));
    println!("{}", withdraw(&mut balance, 9000));
    println!("left: {balance}");
}
```
```check
takes the money: { let mut b = 5000; let ok = withdraw(&mut b, 2000); (ok, b) } => (true, 3000)
refuses when there isn't enough: { let mut b = 100; let ok = withdraw(&mut b, 200); (ok, b) } => (false, 100)
can empty the account: { let mut b = 100; let ok = withdraw(&mut b, 100); (ok, b) } => (true, 0)
```

# Exercise: Double every number

Double each number in the list, in place. `&mut [i32]` means "a borrowed row of numbers that I may change". Looping over it gives you a `&mut i32` each time.

hint: `for n in numbers` works, and each `n` is a `&mut i32`.
hint: Inside the loop: `*n *= 2;`. The first `*` reaches the number, and `*=` multiplies it.

```start
fn double_all(numbers: &mut [i32]) {
    todo!()
}

fn main() {
    let mut numbers = [1, 2, 3];
    double_all(&mut numbers);
    println!("{numbers:?}");
}
```
```solution
fn double_all(numbers: &mut [i32]) {
    for n in numbers {
        *n *= 2;
    }
}

fn main() {
    let mut numbers = [1, 2, 3];
    double_all(&mut numbers);
    println!("{numbers:?}");
}
```
```check
doubles each one: { let mut n = [1, 2, 3]; double_all(&mut n); n } => [2, 4, 6]
negative and zero: { let mut n = [-5, 0]; double_all(&mut n); n } => [-10, 0]
twice makes four times: { let mut n = [3]; double_all(&mut n); double_all(&mut n); n } => [12]
```
