# Functions
stage: Basics
learn: Write functions with inputs and an answer
learn: Know why the last line has no semicolon
learn: Break a problem into small functions
react: A function like a component: inputs come in, a result goes out. The types of the inputs are required, like props you must declare.

A function is a named piece of work. You write it once and use it as often as you like. You've been using `main` and `println!` already. Now you'll write your own.

```rust
fn greet(name: &str) {
    println!("Good morning, {name}!");
}

fn main() {
    greet("Tunde");
    greet("Amaka");
}
```
```output
Good morning, Tunde!
Good morning, Amaka!
```

`greet` has one input, called a parameter. It has a name, `name`, and a type, `&str`, which means text. You must always write the types of parameters. That way anyone can see how to use a function without reading its inside.

The order in the file doesn't matter. `greet` could go below `main` and it would still work.

## Giving back an answer

Printing shows something on screen. Returning gives a value back to the code that asked, so it can use it. Write the type of the answer after `->`.

```rust
fn area(width: f64, height: f64) -> f64 {
    width * height
}

fn main() {
    let room = area(4.0, 3.5);
    let kitchen = area(3.0, 3.0);
    println!("Room: {room}, kitchen: {kitchen}");
    println!("Together: {}", room + kitchen);
}
```
```output
Room: 14, kitchen: 9
Together: 23
```

If `area` printed the number instead of returning it, you couldn't add the two rooms together. As a rule, let functions return values and let `main` do the printing.

## The missing semicolon

The last line of `area` has no semicolon, and that's on purpose. A line without one is an expression: it has a value, and as the last line that value is the answer. Add a semicolon and it becomes a plain instruction with no value. This is the most common early mistake in Rust:

```rust fails
fn add(a: i32, b: i32) -> i32 {
    a + b;
}

fn main() {
    println!("{}", add(1, 2));
}
```
```output
error[E0308]: mismatched types
```

The compiler even points at the semicolon and tells you to remove it.

There's also a `return` word. Use it to leave a function early. For the normal answer at the end, just write the value.

```rust
fn ticket_price(age: u32) -> u32 {
    if age < 5 {
        return 0; // small children are free, stop here
    }
    let full = 1500;
    full - 200 // online discount
}

fn main() {
    println!("{} {}", ticket_price(3), ticket_price(30));
}
```
```output
0 1300
```

## Blocks have values too

Any `{ }` block can have a value, by the same rule. It's a neat way to keep helper variables out of the way:

```rust
fn main() {
    let total = {
        let price = 250;
        let quantity = 4;
        price * quantity
    };
    println!("{total}"); // price and quantity don't exist out here
}
```
```output
1000
```

## Functions that use functions

Real programs are small functions that call each other. Each does one thing, so each is easy to read, check and reuse.

```rust
fn subtotal(price: f64, quantity: u32) -> f64 {
    price * quantity as f64
}

fn with_vat(amount: f64) -> f64 {
    amount * 1.075
}

fn main() {
    println!("{:.2}", with_vat(subtotal(2000.0, 3)));
}
```
```output
6450.00
```

Read it from the inside out: `subtotal` runs first, and its answer goes into `with_vat`.

> **Common mistakes.** A semicolon after the answer, forgetting `-> type` on a function that returns something, and passing `5` where the function wants an `f64` (write `5.0`).

? What's wrong with `fn half(n: f64) { n / 2.0 }`?
= It gives back a value but never says so. It needs `-> f64` after the brackets.

? A function prints its result but doesn't return it. What can't you do?
= Use the result anywhere else. You can't store it, add to it or check it. It only appears on screen.

# Exercise: Rectangle helper

Write two functions from scratch this time. `area` multiplies the sides, and `perimeter` adds up all four. Both take a `width` and a `height` as `u32` and return a `u32`.

The code doesn't compile until both exist.

hint: Start with `fn area(width: u32, height: u32) -> u32 {`
hint: The perimeter is `2 * (width + height)`.

```start broken
// write area and perimeter here

fn main() {
    println!("area {}", area(5, 3));
    println!("perimeter {}", perimeter(5, 3));
}
```
```solution
fn area(width: u32, height: u32) -> u32 {
    width * height
}

fn perimeter(width: u32, height: u32) -> u32 {
    2 * (width + height)
}

fn main() {
    println!("area {}", area(5, 3));
    println!("perimeter {}", perimeter(5, 3));
}
```
```check
area of 5 by 3: area(5, 3) => 15
perimeter of 5 by 3: perimeter(5, 3) => 16
a square: (area(4, 4), perimeter(4, 4)) => (16, 16)
```

# Exercise: Body mass index

BMI is weight in kilograms divided by height in metres squared. Someone who weighs 70 kg and is 1.75 m tall has a BMI of about 22.9.

Write `square` first, then use it inside `bmi`. Then `round1` should round to one decimal place: multiply by 10, call `.round()`, and divide by 10.

hint: `weight / square(height)`
hint: `(n * 10.0).round() / 10.0`

```start
fn square(n: f64) -> f64 {
    todo!()
}

fn bmi(weight: f64, height: f64) -> f64 {
    todo!()
}

fn round1(n: f64) -> f64 {
    todo!()
}

fn main() {
    println!("{}", round1(bmi(70.0, 1.75)));
}
```
```solution
fn square(n: f64) -> f64 {
    n * n
}

fn bmi(weight: f64, height: f64) -> f64 {
    weight / square(height)
}

fn round1(n: f64) -> f64 {
    (n * 10.0).round() / 10.0
}

fn main() {
    println!("{}", round1(bmi(70.0, 1.75)));
}
```
```check
square works: square(1.5) => 2.25
bmi of 80 kg at 2 m: bmi(80.0, 2.0) => 20.0
round1 keeps one decimal: round1(3.14159) => 3.1
all three together: round1(bmi(70.0, 1.75)) => 22.9
```

# Exercise: Split the bill

Friends share a restaurant bill. First add the tip, which is a percentage of the bill, then share it equally. A bill of 9000 with a 10% tip between 3 people is 3300 each.

If there are 0 people, return `0.0` early, because dividing by zero makes no sense.

hint: Start with `if people == 0 { return 0.0; }`
hint: The tip is `bill * tip_percent / 100.0`.

```start
fn each_pays(bill: f64, tip_percent: f64, people: u32) -> f64 {
    todo!()
}

fn main() {
    println!("{:.2}", each_pays(9000.0, 10.0, 3));
}
```
```solution
fn each_pays(bill: f64, tip_percent: f64, people: u32) -> f64 {
    if people == 0 {
        return 0.0;
    }
    let tip = bill * tip_percent / 100.0;
    (bill + tip) / people as f64
}

fn main() {
    println!("{:.2}", each_pays(9000.0, 10.0, 3));
}
```
```check
three friends with a tip: each_pays(9000.0, 10.0, 3) => 3300.0
no tip: each_pays(5000.0, 0.0, 2) => 2500.0
nobody came: each_pays(5000.0, 10.0, 0) => 0.0
```
