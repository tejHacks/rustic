//! title: Structs and methods
//! stage: The heart of Rust
//! react: A struct is a TypeScript `interface` that really exists. `impl` adds its methods, and `..old` is the spread operator.
//! try: Add a `rename(&mut self, name: &str)` method and use it.
//! try: Remove `#[derive(Debug)]` and see what `{:?}` needs.
//!
//! A struct groups named fields. An `impl` block holds its functions.
//!
//! Look at the first parameter to see what a method may do: `&self` reads, `&mut self`
//! changes, and `self` uses the value up. `derive` writes common abilities for you, such as
//! printing for debugging.

#[derive(Debug, Clone)]
struct Player {
    name: String,
    level: u32,
    health: u32,
}

impl Player {
    fn new(name: &str) -> Self {
        Player { name: name.to_string(), level: 1, health: 100 }
    }
    fn is_alive(&self) -> bool {
        self.health > 0
    }
    fn hit(&mut self, damage: u32) {
        self.health = self.health.saturating_sub(damage);
    }
}

fn main() {
    let mut hero = Player::new("Ada");
    hero.hit(30);
    println!("{} (level {}) is alive: {}", hero.name, hero.level, hero.is_alive());

    let veteran = Player { level: 50, ..hero.clone() };
    println!("{hero:?}");
    println!("{veteran:#?}"); // # spreads it over several lines
}
