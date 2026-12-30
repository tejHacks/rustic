//! title: Traits
//! stage: Going deeper
//! react: A trait is an `interface` you can add to any type later, even one you didn't write. That's how `.shout()` lands on `str` below.
//! try: Write `impl Summary for i32` and call `news(&5)`.
//! try: Give `Tweet` its own `preview` method to replace the default.
//!
//! A trait describes what a type can do. Types opt in with `impl Trait for Type`. Traits can
//! come with default methods.
//!
//! You've used them already: `Display` for `{}`, `Debug` for `{:?}`, `Clone`, `Default` and
//! `From`. Operators such as `+` are traits too.

use std::ops::Add;

trait Summary {
    fn author(&self) -> String;
    fn preview(&self) -> String {
        format!("Read more from {}...", self.author())
    }
}

struct Article { writer: String, title: String }
struct Tweet { handle: String }

impl Summary for Article {
    fn author(&self) -> String { self.writer.clone() }
    fn preview(&self) -> String { format!("{} by {}", self.title, self.writer) }
}
impl Summary for Tweet {
    fn author(&self) -> String { format!("@{}", self.handle) }
}

fn news(item: &impl Summary) {
    println!("{}", item.preview());
}

trait Shout { fn shout(&self) -> String; }
impl Shout for str {
    fn shout(&self) -> String { self.to_uppercase() + "!" }
}

#[derive(Debug, Clone, Copy)]
struct Point { x: i32, y: i32 }
impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point { Point { x: self.x + other.x, y: self.y + other.y } }
}

fn main() {
    news(&Article { writer: "Grace".into(), title: "Compilers".into() });
    news(&Tweet { handle: "ferris".into() });
    println!("{}", "hello".shout());
    println!("{:?}", Point { x: 1, y: 2 } + Point { x: 10, y: 20 });
}
