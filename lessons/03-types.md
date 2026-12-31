# Data types
stage: Basics
learn: Choose between whole numbers, decimals, true/false and text
learn: Convert one number type to another
learn: Group values in tuples and arrays
react: Like TypeScript, but the types are real. They decide how much memory is used, and they still exist when the program runs.

Every value in Rust has a type. The type says what kind of value it is and what you can do with it. You can multiply two numbers, but multiplying two names makes no sense, and Rust stops you before the program runs.

## The everyday types

```rust
fn main() {
    let age: i32 = 25; // a whole number
    let height: f64 = 1.75; // a number with a decimal point
    let is_student: bool = true; // true or false
    let grade: char = 'A'; // one character, in single quotes
    let name: &str = "Chidi"; // text, in double quotes

    println!("{name}, {age}, {height}m, grade {grade}, student: {is_student}");
}
```
```output
Chidi, 25, 1.75m, grade A, student: true
```

The part after the `:` is the type. You can usually leave it out, because Rust works it out from the value: `25` is an `i32`, `1.75` is an `f64`. Write it when Rust can't tell, or when you want a different one.

## Whole numbers come in sizes

The name tells you two things. The letter says if it can be negative (`i`) or not (`u`, for unsigned). The number says how many bits it uses, which decides how big it can get.

- `u8`: 0 to 255. Good for a byte or a colour.
- `i32`: about minus 2 billion to 2 billion. The default, and good for most things.
- `u32`: 0 to about 4 billion.
- `i64` and `u64`: enormous numbers. Use them for money in kobo, or populations.
- `usize`: for counting and positions in a list. Rust uses it for lengths.

## Doing sums

The operators are `+ - * /` and `%`, which gives what's left over after dividing. Watch what happens when you divide whole numbers:

```rust
fn main() {
    println!("17 / 5 = {}", 17 / 5); // whole numbers: the rest is dropped
    println!("17 % 5 = {}", 17 % 5); // the rest
    println!("17.0 / 5.0 = {}", 17.0 / 5.0); // decimals

    let third = 10.0 / 3.0;
    println!("{third}");
    println!("{third:.2}"); // :.2 shows two decimal places
}
```
```output
17 / 5 = 3
17 % 5 = 2
17.0 / 5.0 = 3.4
3.3333333333333335
3.33
```

## Converting between number types

Rust never mixes number types for you. An `i32` times an `f64` is an error, even though it looks harmless:

```rust fails
fn main() {
    let quantity = 3;
    let price = 19.99;
    println!("{}", quantity * price);
}
```
```output
error[E0277]: cannot multiply `{integer}` by `{float}`
```

You convert with `as`. This makes it obvious where a number changes type:

```rust
fn main() {
    let quantity = 3;
    let price = 19.99;
    println!("{:.2}", quantity as f64 * price);

    println!("{}", 7.9 as i32); // the decimal part is cut off, not rounded
}
```
```output
59.97
7
```

## Tuples and arrays

A tuple groups a few values, which can have different types. You reach them by position with `.0`, `.1` and so on. An array is a row of values of the same type, with a fixed length. You reach them with `[0]`, `[1]`. Both start counting from 0.

```rust
fn main() {
    let person = ("Bola", 31);
    println!("{} is {}", person.0, person.1);

    let (name, age) = person; // take it apart in one go
    println!("{name} again, still {age}");

    let scores = [70, 85, 90];
    println!("first {}, last {}, count {}", scores[0], scores[2], scores.len());
}
```
```output
Bola is 31
Bola again, still 31
first 70, last 90, count 3
```

## How the exercises work from here

From now on you'll fill in functions. You'll learn all about them in the next lesson, but you only need this much today:

```text
fn double(n: i32) -> i32 {
    n * 2
}

n: i32   the input is a whole number called n
-> i32   the answer is a whole number
n * 2    the last line, with no semicolon, is the answer
```

Where you see `todo!()`, delete it and write your answer in its place. Then press **Check**.

> **Common mistakes.** Writing `10 / 4` and expecting 2.5. Both are whole numbers, so you get 2. Write `10.0 / 4.0`. Also, `'A'` is one character but `"A"` is text. They are different types.

? What is `9 / 2`? And `9 % 2`?
= `4` and `1`. Two goes into nine four times, with one left over.

? Which type fits a person's bank balance in naira and kobo, if you store it as kobo?
= `i64`. It's a whole number, so nothing is lost to rounding, it can be negative, and it's big enough.

# Exercise: Sum of four numbers

Return the sum of the four numbers. `sum(1, 2, 3, 4)` should give `10`.

hint: Use the names of the inputs: `a`, `b`, `c` and `d`.
hint: There's no semicolon at the end, because this line is the answer.

```start
fn sum(a: i32, b: i32, c: i32, d: i32) -> i32 {
    todo!()
}

fn main() {
    println!("{}", sum(1, 2, 3, 4));
}
```
```solution
fn sum(a: i32, b: i32, c: i32, d: i32) -> i32 {
    a + b + c + d
}

fn main() {
    println!("{}", sum(1, 2, 3, 4));
}
```
```check
adds small numbers: sum(1, 2, 3, 4) => 10
adds bigger numbers: sum(100, 250, 50, 600) => 1000
handles negative numbers: sum(-5, 5, -10, 3) => -7
```

# Exercise: Simple interest calculator

Simple interest is `principal × rate × years ÷ 100`. The principal is the money you start with, and the rate is a percentage. So ₦1000 at 5% for 2 years earns ₦100.

Look at the types: `years` is a whole number, but the others are decimals. You'll need to convert it.

hint: `years as f64` turns the whole number into a decimal.
hint: `principal * rate * years as f64 / 100.0`

```start
fn simple_interest(principal: f64, rate: f64, years: i32) -> f64 {
    todo!()
}

fn main() {
    println!("{:.2}", simple_interest(1000.0, 5.0, 2));
}
```
```solution
fn simple_interest(principal: f64, rate: f64, years: i32) -> f64 {
    principal * rate * years as f64 / 100.0
}

fn main() {
    println!("{:.2}", simple_interest(1000.0, 5.0, 2));
}
```
```check
two years at 5%: simple_interest(1000.0, 5.0, 2) => 100.0
half a percent matters: simple_interest(2000.0, 2.5, 4) => 200.0
no years means no interest: simple_interest(5000.0, 10.0, 0) => 0.0
```

# Exercise: Temperature converter

Write both directions. To go from Celsius to Fahrenheit, multiply by 9, divide by 5, then add 32. To come back, take away 32 first, then multiply by 5 and divide by 9.

hint: Use decimals everywhere: `9.0`, `5.0` and `32.0`.
hint: Coming back, the subtraction must happen first, so put it in brackets: `(f - 32.0)`.

```start
fn to_fahrenheit(c: f64) -> f64 {
    todo!()
}

fn to_celsius(f: f64) -> f64 {
    todo!()
}

fn main() {
    println!("{}", to_fahrenheit(30.0));
    println!("{}", to_celsius(86.0));
}
```
```solution
fn to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn main() {
    println!("{}", to_fahrenheit(30.0));
    println!("{}", to_celsius(86.0));
}
```
```check
water freezes: to_fahrenheit(0.0) => 32.0
water boils: to_fahrenheit(100.0) => 212.0
a hot day in Fahrenheit: to_celsius(86.0) => 30.0
the two scales meet at -40: to_celsius(-40.0) => -40.0
```

# Exercise: Hours, minutes, seconds

Turn a number of seconds into a tuple of hours, minutes and seconds. `split_time(3725)` is `(1, 2, 5)`: 1 hour, 2 minutes and 5 seconds.

This is what `/` and `%` are for. One counts the whole hours, the other gives what's left.

hint: There are 3600 seconds in an hour, so the hours are `total / 3600` and the seconds left over are `total % 3600`.
hint: Divide what's left by 60 for the minutes. The seconds are `total % 60`.

```start
fn split_time(total: u32) -> (u32, u32, u32) {
    todo!()
}

fn main() {
    println!("{:?}", split_time(3725)); // {:?} can print a tuple
}
```
```solution
fn split_time(total: u32) -> (u32, u32, u32) {
    (total / 3600, total % 3600 / 60, total % 60)
}

fn main() {
    println!("{:?}", split_time(3725)); // {:?} can print a tuple
}
```
```check
one hour, two minutes, five seconds: split_time(3725) => (1, 2, 5)
less than a minute: split_time(59) => (0, 0, 59)
exactly one hour: split_time(3600) => (1, 0, 0)
```
