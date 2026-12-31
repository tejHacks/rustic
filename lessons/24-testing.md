# Testing
stage: Bigger programs
learn: Write tests that check your code for you
learn: Choose which cases are worth testing
learn: Test that errors happen when they should
react: Jest or Vitest with nothing to install. Tests can sit right beside the code.

You've been using tests since the first exercises: every tick you got came from one. Now you'll write them. A test is a function that runs your code and complains if the answer is wrong. Once it exists, it checks the same thing for ever, every time you change something.

In the editor, this sample gets a **Run tests** button. **Run it** only runs `main`.

```rust
fn slugify(title: &str) -> String {
    title.to_lowercase().split_whitespace().collect::<Vec<_>>().join("-")
}

fn main() {
    println!("{}", slugify("Hello Rust World"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_words_with_dashes() {
        assert_eq!(slugify("Hello Rust World"), "hello-rust-world");
    }

    #[test]
    fn ignores_extra_spaces() {
        assert_eq!(slugify("  a   b "), "a-b");
    }
}
```
```output
hello-rust-world
```

- `#[test]` marks a function as a test.
- `#[cfg(test)]` means "only include this when testing", so tests never end up in your real program.
- `use super::*;` brings in everything from the module around it, private things as well.

On your own computer, `cargo test` finds and runs them all.

## The ways to check

```rust
fn main() {
    assert!(5 > 3); // must be true
    assert_eq!(2 + 2, 4); // must be equal. Shows both when they aren't
    assert_ne!("a", "b"); // must be different
    assert!([1, 2].contains(&2), "you can add your own message");
    println!("all good");
}
```
```output
all good
```

They work anywhere, not only in tests. When one is wrong, it panics, and that is what makes a test fail:

```rust fails
fn main() {
    let total = 2 + 2;
    assert_eq!(total, 5, "the till is wrong");
}
```
```output
assertion `left == right` failed: the till is wrong
```

## What to test

You can't test every input, so pick the ones where mistakes hide:

- A normal case.
- The edges: zero, one, empty, exactly on the limit, one past the limit.
- What should be refused.
- Any bug you've just fixed, so it can't come back.

Give each test a name that says what should happen. When `refuses_an_empty_name` fails, you know what's broken before you open the file.

## Testing errors

Check an `Err` like any other value. If the code should panic, say so with `#[should_panic]`.

```rust
fn age(text: &str) -> Result<u32, String> {
    let age: u32 = text.parse().map_err(|_| "not a number".to_string())?;
    if age > 130 { Err("too old".to_string()) } else { Ok(age) }
}

fn main() {
    println!("{:?} {:?}", age("30"), age("131"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_is_allowed() {
        assert_eq!(age("130"), Ok(130));
    }

    #[test]
    fn past_the_limit_is_refused() {
        assert_eq!(age("131"), Err("too old".to_string()));
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn reading_past_the_end_panics() {
        let empty: Vec<i32> = vec![];
        let _ = empty[0];
    }
}
```
```output
Ok(30) Err("too old")
```

> **Common mistakes.** Writing a test that can't fail, because it only checks that the code ran. To be sure a test works, break the code on purpose and watch the test go red.

? You write `if score >= 50` for a pass. Which scores should you test?
= 49 and 50, the two sides of the limit. If you wrote `>` by mistake, 50 catches it.

? Why write a test for a bug you have already fixed?
= It proves the fix works, and it fails if someone brings the bug back.

# Exercise: Make the tests pass

Someone wrote the tests and left the function for you. This is called test-driven development: the tests say what to build. Read them, then write `username`.

hint: Four things: trim, make lowercase, turn spaces into `_`, and return an error for anything under 3 characters.
hint: `if name.chars().count() < 3 { return Err("too short".to_string()); }`

```start
fn username(text: &str) -> Result<String, String> {
    todo!()
}

fn main() {
    println!("{:?}", username("Ada King"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_it_lowercase() {
        assert_eq!(username("BAYO"), Ok("bayo".to_string()));
    }
    #[test]
    fn spaces_inside_become_underscores() {
        assert_eq!(username("Ada King"), Ok("ada_king".to_string()));
    }
    #[test]
    fn spaces_outside_are_removed() {
        assert_eq!(username("  chi "), Ok("chi".to_string()));
    }
    #[test]
    fn refuses_short_names() {
        assert_eq!(username(" ab "), Err("too short".to_string()));
    }
}
```
```solution
fn username(text: &str) -> Result<String, String> {
    let name = text.trim().to_lowercase().replace(' ', "_");
    if name.chars().count() < 3 {
        return Err("too short".to_string());
    }
    Ok(name)
}

fn main() {
    println!("{:?}", username("Ada King"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_it_lowercase() {
        assert_eq!(username("BAYO"), Ok("bayo".to_string()));
    }
    #[test]
    fn spaces_inside_become_underscores() {
        assert_eq!(username("Ada King"), Ok("ada_king".to_string()));
    }
    #[test]
    fn spaces_outside_are_removed() {
        assert_eq!(username("  chi "), Ok("chi".to_string()));
    }
    #[test]
    fn refuses_short_names() {
        assert_eq!(username(" ab "), Err("too short".to_string()));
    }
}
```
```check
makes it lowercase: username("BAYO") => Ok("bayo".to_string())
spaces inside become underscores: username("Ada King") => Ok("ada_king".to_string())
spaces outside are removed: username("  chi ") => Ok("chi".to_string())
refuses short names: username(" ab ") => Err("too short".to_string())
```

# Exercise: Write a test that catches the bug

Now you're the tester. `check_shipping` is given a function that works out delivery, and must use `assert!` or `assert_eq!` to check it. The rules it should follow:

- Orders under 10000 pay 1500.
- Orders of 10000 or more are free.

We run your test on one correct version and three broken ones. It must stay quiet for the correct one and panic for each of the others.

hint: One of the broken versions uses `>` where it should use `>=`. Which order value shows the difference?
hint: Check four values: 0, 9999, 10000 and 50000.

```start
fn check_shipping(shipping: fn(u32) -> u32) {
    assert_eq!(shipping(5000), 1500);
    // add the cases that matter
}

fn main() {
    check_shipping(|order| if order >= 10000 { 0 } else { 1500 });
    println!("the correct version passes");
}
```
```solution
fn check_shipping(shipping: fn(u32) -> u32) {
    assert_eq!(shipping(0), 1500);
    assert_eq!(shipping(9999), 1500);
    assert_eq!(shipping(10000), 0, "exactly on the limit is free");
    assert_eq!(shipping(50000), 0);
}

fn main() {
    check_shipping(|order| if order >= 10000 { 0 } else { 1500 });
    println!("the correct version passes");
}
```
```check
accepts the correct version: { check_shipping(|o| if o >= 10000 { 0 } else { 1500 }); true } => true
catches the wrong limit: std::panic::catch_unwind(|| check_shipping(|o| if o > 10000 { 0 } else { 1500 })).is_err() => true
catches a version that's never free: std::panic::catch_unwind(|| check_shipping(|_| 1500)).is_err() => true
catches a limit that's too low: std::panic::catch_unwind(|| check_shipping(|o| if o >= 9000 { 0 } else { 1500 })).is_err() => true
```

# Exercise: Find and fix three bugs

This function should return the middle value of a list, called the median. For an even count, it's the average of the two in the middle. For an empty list it's `None`. It has three bugs. Use the checks to find them.

hint: What does "middle" mean if the numbers aren't in order?
hint: What is `(1 + 2) / 2` for whole numbers? Convert with `as f64` before dividing.
hint: With 4 items, the middle two are at positions 1 and 2. That's `mid - 1` and `mid`, where `mid` is `len / 2`.

```start
fn median(numbers: &[i32]) -> Option<f64> {
    if numbers.is_empty() {
        return Some(0.0);
    }
    let sorted = numbers.to_vec();
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Some(sorted[mid] as f64)
    } else {
        Some(((sorted[mid - 1] + sorted[mid]) / 2) as f64)
    }
}

fn main() {
    println!("{:?}", median(&[5, 1, 3]));
}
```
```solution
fn median(numbers: &[i32]) -> Option<f64> {
    if numbers.is_empty() {
        return None;
    }
    let mut sorted = numbers.to_vec();
    sorted.sort();
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Some(sorted[mid] as f64)
    } else {
        Some((sorted[mid - 1] + sorted[mid]) as f64 / 2.0)
    }
}

fn main() {
    println!("{:?}", median(&[5, 1, 3]));
}
```
```check
already in order: median(&[1, 2, 3]) => Some(2.0)
out of order: median(&[5, 1, 3]) => Some(3.0)
an even count: median(&[1, 2, 3, 4]) => Some(2.5)
an empty list: median(&[]) => None
```
