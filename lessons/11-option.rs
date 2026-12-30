//! title: Option: no more null
//! stage: The heart of Rust
//! react: `Option<User>` is `User | null`, but you can't use it until you've checked. `?.` and `??` become `.map` and `.unwrap_or`.
//! try: Look up "Zed" instead and follow what happens.
//! try: Replace the `if let` with a `match` that handles `Some` and `None`.
//!
//! Rust has no null. A value that might be missing has the type `Option<T>`, which is
//! either `Some(value)` or `None`. You can't forget to check, because the types won't let you.
//!
//! `if let` handles the case you care about, and `let ... else` leaves early when it's missing.

struct User {
    name: &'static str,
    email: Option<&'static str>,
}

fn find<'a>(users: &'a [User], name: &str) -> Option<&'a User> {
    users.iter().find(|u| u.name == name)
}

fn domain(users: &[User], name: &str) -> Option<String> {
    let user = find(users, name)?; // None leaves the function here
    let (_, domain) = user.email?.split_once('@')?;
    Some(domain.to_uppercase())
}

fn main() {
    let users = [
        User { name: "Ada", email: Some("ada@example.com") },
        User { name: "Ben", email: None },
    ];
    if let Some(user) = find(&users, "Ada") {
        println!("Found {}", user.name);
    }
    for name in ["Ada", "Ben", "Zed"] {
        println!("{name}: {}", domain(&users, name).unwrap_or("no domain".into()));
    }
    let Some(ben) = find(&users, "Ben") else { return };
    println!("Ben has an email: {}", ben.email.is_some());
}
