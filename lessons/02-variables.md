# Variables
stage: Basics
learn: Give a value a name with `let`
learn: Allow a value to change with `mut`
learn: Know when to use a constant, and what shadowing is
react: `let` in Rust behaves like `const` in JavaScript, and `let mut` behaves like `let`. Even then, nothing re-renders. It's just a value.

A variable is a name for a value. You make one with `let`, then use the name wherever you want the value.

```rust
fn main() {
    let price = 500;
    let quantity = 3;
    let total = price * quantity;

    println!("{quantity} items at {price} each");
    println!("Total: {total}");
}
```
```output
3 items at 500 each
Total: 1500
```

Names use small letters with underscores between words, like `unit_price`. That style is called snake case, and Rust warns you if you use another.

## Variables don't change unless you say so

This surprises most people. Once a variable has a value, you can't give it another one:

```rust fails
fn main() {
    let score = 10;
    println!("{score}");
    score = 20;
    println!("{score}");
}
```
```output
error[E0384]: cannot assign twice to immutable variable `score`
```

Why so strict? When you read `let score = 10`, you know it's 10 all the way down. You never have to hunt for the line that changed it. A lot of bugs are values that changed when nobody expected it.

When a value really does need to change, say so with `mut`, short for mutable:

```rust
fn main() {
    let mut score = 10;
    println!("Start: {score}");

    score = 20; // replace it
    println!("Replaced: {score}");

    score += 5; // short for: score = score + 5
    println!("After a bonus: {score}");
}
```
```output
Start: 10
Replaced: 20
After a bonus: 25
```

There are matching short forms for the other sums: `-=`, `*=` and `/=`.

## Reusing a name: shadowing

You can use `let` again with the same name. This makes a new variable that hides the old one. It's called shadowing, and it's handy when you change a value in steps and don't need the earlier versions.

```rust
fn main() {
    let price = 1000;
    let price = price + 75; // delivery
    let price = price * 2; // two of them
    println!("{price}");

    let spaces = "   ";
    let spaces = spaces.len(); // was text, now a number
    println!("{spaces} spaces");
}
```
```output
2150
3 spaces
```

The difference from `mut`: with shadowing you get a new variable, so it can even be a different type. With `mut` it's the same variable, so the type must stay the same.

## Constants

For a value that is fixed for the whole program, use `const`. Constants have capital names, and you must write their type (here `i32`, a whole number). They can sit outside `main`, so every function can use them.

```rust
const MAX_PLAYERS: i32 = 11;

fn main() {
    let playing = 9;
    println!("Room for {} more", MAX_PLAYERS - playing);
}
```
```output
Room for 2 more
```

> **Common mistakes.** Adding `mut` to everything "just in case". Start without it. If you need it, the compiler tells you, and it also warns you about any `mut` you don't use.

? What does this print? `let x = 5; let x = x * 2; println!("{x}");`
= `10`. The second `let` makes a new `x` from the old one. No `mut` is needed.

? When is `let mut` better than shadowing?
= When the same thing changes over time, such as a score or a counter. Shadowing suits a few one-off steps.

# Exercise: Count the visitors

A shop starts the day with 0 visitors. Then 12 people come in, and later 8 more. The program doesn't compile yet. Fix it so it prints:

```text
Visitors: 20
```

hint: Read the error. It tells you exactly which word is missing.
hint: `let mut visitors = 0;`

```start broken
fn main() {
    let visitors = 0;
    visitors += 12;
    visitors += 8;
    println!("Visitors: {visitors}");
}
```
```solution
fn main() {
    let mut visitors = 0;
    visitors += 12;
    visitors += 8;
    println!("Visitors: {visitors}");
}
```
```prints
Visitors: 20
```

# Exercise: Swap two values

`a` holds 1 and `b` holds 2. Swap them, so `a` holds 2 and `b` holds 1. Don't type the numbers again, and don't touch the `println!`. It should print:

```text
a = 2, b = 1
```

If you write `a = b;` first, the old value of `a` is lost. Where could you keep it?

hint: Use a third variable to remember the old `a`.
hint: `let old_a = a;` then `a = b;` then one more line.

```start
fn main() {
    let mut a = 1;
    let mut b = 2;

    // swap them here
    a += 0;
    b += 0;

    println!("a = {a}, b = {b}");
}
```
```solution
fn main() {
    let mut a = 1;
    let mut b = 2;

    let old_a = a;
    a = b;
    b = old_a;

    println!("a = {a}, b = {b}");
}
```
```prints
a = 2, b = 1
```

# Exercise: Phone credit

You load ₦1000 of phone credit. A call costs ₦15 a minute and you talk for 20 minutes. Then you buy a data plan for ₦350. Use a constant for the price of a minute and a `mut` variable for the credit. Print the credit after each step:

```text
After the call: 700
After the data: 350
```

hint: Put `const PRICE_PER_MINUTE: i32 = 15;` above `main`.
hint: The call is `credit -= PRICE_PER_MINUTE * 20;`

```start
// add the constant here

fn main() {
    let credit = 1000;
    println!("After the call: {credit}");
    println!("After the data: {credit}");
}
```
```solution
const PRICE_PER_MINUTE: i32 = 15;

fn main() {
    let mut credit = 1000;
    credit -= PRICE_PER_MINUTE * 20;
    println!("After the call: {credit}");
    credit -= 350;
    println!("After the data: {credit}");
}
```
```prints
After the call: 700
After the data: 350
```
