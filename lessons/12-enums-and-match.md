# Enums and match
stage: Choices and errors
learn: Describe "one of these" with an enum
learn: Give each choice its own data
learn: Handle every case with `match`
react: Like a TypeScript union such as `'loading' | 'error' | 'done'`, but each case can carry its own data, and the compiler checks that you handled them all.

A struct says a value has this and this and this. An enum says a value is this or this or this. A traffic light is red, amber or green, and never two at once.

```rust
enum Light {
    Red,
    Amber,
    Green,
}

fn advice(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Amber => "get ready",
        Light::Green => "go",
    }
}

fn main() {
    for light in [Light::Red, Light::Amber, Light::Green] {
        println!("{}", advice(light));
    }
}
```
```output
stop
get ready
go
```

The choices are called variants, and you write them with `::`. `match` compares the value with each line, called an arm, and runs the one that fits. Like `if`, it has a value. (`&'static str` is the type of text written in quotes. Read it as `&str` for now.)

You could have used text, like `"red"`. But then a typo such as `"rde"` would compile and fail quietly. With an enum, a wrong name doesn't compile.

## You can't forget a case

If you add a variant and forget to handle it, Rust tells you every place that needs updating. This is one of the best things about the language.

```rust fails
enum Light {
    Red,
    Green,
}

fn main() {
    let light = Light::Red;
    match light {
        Light::Red => println!("stop"),
    }
    let _ = Light::Green;
}
```
```output
error[E0004]: non-exhaustive patterns: `Light::Green` not covered
```

## Variants that carry data

Each variant can hold different data. This is where enums become really useful.

```rust
enum Payment {
    Cash,
    Card { last_four: String },
    Transfer(String, u32), // bank, and a reference number
}

fn describe(payment: &Payment) -> String {
    match payment {
        Payment::Cash => "paid in cash".to_string(),
        Payment::Card { last_four } => format!("card ending {last_four}"),
        Payment::Transfer(bank, reference) => format!("{bank} transfer #{reference}"),
    }
}

fn main() {
    let payments = [
        Payment::Cash,
        Payment::Card { last_four: "1234".to_string() },
        Payment::Transfer("GTB".to_string(), 881),
    ];
    for payment in &payments {
        println!("{}", describe(payment));
    }
}
```
```output
paid in cash
card ending 1234
GTB transfer #881
```

The arm does two jobs at once: it checks which variant this is, and it gives names to the data inside.

## Matching numbers, ranges and more

`match` isn't only for enums.

```rust
fn describe(n: i32) -> &'static str {
    match n {
        0 => "nothing",
        1 | 2 => "one or two", // | means or
        3..=9 => "a few",
        n if n < 0 => "negative", // an extra condition
        _ => "a lot", // _ matches anything left
    }
}

fn main() {
    for n in [0, 2, 7, -4, 50] {
        println!("{n}: {}", describe(n));
    }
}
```
```output
0: nothing
2: one or two
7: a few
-4: negative
50: a lot
```

## When you only care about one case

A `match` with one interesting arm is long-winded. `if let` does the same in less space, and `matches!` gives a plain `true` or `false`.

```rust
#[derive(Debug)]
enum Message {
    Text(String),
    Quit,
}

fn main() {
    let message = Message::Text("hi".to_string());
    if let Message::Text(body) = &message {
        println!("they said {body}");
    }
    println!("{}", matches!(message, Message::Quit));
    println!("{:?}", Message::Quit);
}
```
```output
they said hi
false
Quit
```

> **Common mistakes.** Using `_` for enums out of laziness. It works, but if you add a variant later, Rust can't warn you about it. List the variants when there are only a few.

? You're storing whether an order is waiting, shipped (with a tracking code) or cancelled (with a reason). Struct or enum?
= An enum. It's one of the three, and each has different data: `Waiting`, `Shipped(String)`, `Cancelled(String)`.

? In `match n { 1..=5 => "low", 3 => "three", _ => "other" }`, when do you get "three"?
= Never. Arms are tried in order, and 3 already fits `1..=5`. The compiler warns you about it.

# Exercise: Traffic light timer

Write two methods. `next` returns the light that comes after this one: red, then green, then amber, then red again. `seconds` returns how long it stays on: red 30, green 25, amber 5.

hint: `match self { Light::Red => Light::Green, ... }`
hint: You need one arm for each of the three variants in both methods.

```start
#[derive(Debug, PartialEq)]
enum Light {
    Red,
    Green,
    Amber,
}

impl Light {
    fn next(&self) -> Light {
        todo!()
    }

    fn seconds(&self) -> u32 {
        todo!()
    }
}

fn main() {
    let mut light = Light::Red;
    for _ in 0..4 {
        println!("{light:?} for {}s", light.seconds());
        light = light.next();
    }
}
```
```solution
#[derive(Debug, PartialEq)]
enum Light {
    Red,
    Green,
    Amber,
}

impl Light {
    fn next(&self) -> Light {
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Amber,
            Light::Amber => Light::Red,
        }
    }

    fn seconds(&self) -> u32 {
        match self {
            Light::Red => 30,
            Light::Green => 25,
            Light::Amber => 5,
        }
    }
}

fn main() {
    let mut light = Light::Red;
    for _ in 0..4 {
        println!("{light:?} for {}s", light.seconds());
        light = light.next();
    }
}
```
```check
green follows red: Light::Red.next() => Light::Green
amber follows green: Light::Green.next() => Light::Amber
it goes round again: Light::Red.next().next().next() => Light::Red
how long each stays on: (Light::Red.seconds(), Light::Green.seconds(), Light::Amber.seconds()) => (30, 25, 5)
```

# Exercise: Areas of shapes

Return the area of any shape. A circle's area is `PI` times the radius squared, a rectangle's is width times height, and a triangle's is half of its base times its height. `PI` is already brought in for you.

hint: `Shape::Circle(radius) => PI * radius * radius`
hint: For the rectangle, the pattern is `Shape::Rectangle { width, height }`.

```start
use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

fn area(shape: &Shape) -> f64 {
    todo!()
}

fn main() {
    println!("{:.2}", area(&Shape::Circle(2.0)));
    println!("{}", area(&Shape::Rectangle { width: 3.0, height: 4.0 }));
    println!("{}", area(&Shape::Triangle { base: 6.0, height: 5.0 }));
}
```
```solution
use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => PI * radius * radius,
        Shape::Rectangle { width, height } => width * height,
        Shape::Triangle { base, height } => base * height / 2.0,
    }
}

fn main() {
    println!("{:.2}", area(&Shape::Circle(2.0)));
    println!("{}", area(&Shape::Rectangle { width: 3.0, height: 4.0 }));
    println!("{}", area(&Shape::Triangle { base: 6.0, height: 5.0 }));
}
```
```check
a circle: (area(&Shape::Circle(2.0)) * 100.0).round() => 1257.0
a rectangle: area(&Shape::Rectangle { width: 3.0, height: 4.0 }) => 12.0
a triangle: area(&Shape::Triangle { base: 6.0, height: 5.0 }) => 15.0
```

# Exercise: Move the robot

A robot starts at `(0, 0)`. `Move` changes its position: the first number is added to `x`, the second to `y`. `Home` sends it back to `(0, 0)`. `Say` changes nothing. Follow all the commands and return where it ends up.

hint: Keep `let mut x = 0;` and `let mut y = 0;`, loop over the commands, and `match` each one.
hint: Inside the loop, `dx` and `dy` are references, but `x += dx` still works for numbers.
hint: An arm that does nothing is written `Command::Say(_) => {}`.

```start
enum Command {
    Move(i32, i32),
    Home,
    Say(String),
}

fn follow(commands: &[Command]) -> (i32, i32) {
    todo!()
}

fn main() {
    let commands = [
        Command::Move(2, 3),
        Command::Say("beep".to_string()),
        Command::Move(-1, 4),
        Command::Home,
        Command::Move(1, 1),
    ];
    println!("{:?}", follow(&commands));
}
```
```solution
enum Command {
    Move(i32, i32),
    Home,
    Say(String),
}

fn follow(commands: &[Command]) -> (i32, i32) {
    let mut x = 0;
    let mut y = 0;
    for command in commands {
        match command {
            Command::Move(dx, dy) => {
                x += dx;
                y += dy;
            }
            Command::Home => {
                x = 0;
                y = 0;
            }
            Command::Say(text) => println!("robot: {text}"),
        }
    }
    (x, y)
}

fn main() {
    let commands = [
        Command::Move(2, 3),
        Command::Say("beep".to_string()),
        Command::Move(-1, 4),
        Command::Home,
        Command::Move(1, 1),
    ];
    println!("{:?}", follow(&commands));
}
```
```check
adds up the moves: follow(&[Command::Move(2, 3), Command::Move(-1, 4)]) => (1, 7)
home resets: follow(&[Command::Move(9, 9), Command::Home, Command::Move(1, 1)]) => (1, 1)
talking changes nothing: follow(&[Command::Move(1, 2), Command::Say("hi".to_string())]) => (1, 2)
no commands: follow(&[]) => (0, 0)
```
