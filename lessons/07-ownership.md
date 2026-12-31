# Ownership
stage: Owning data
learn: Say who owns a value and when it's cleaned up
learn: Know when a value moves and when it's copied
learn: Fix the "borrow of moved value" error
react: In JavaScript two variables can point at one object and surprise each other. In Rust each value has exactly one owner.

This is the idea that makes Rust different, and the one people find hardest. Take it slowly. Every later lesson leans on it.

## The problem it solves

Some data has a size that's only known while the program runs, like text a user types. The program asks the computer for memory to hold it, and must give that memory back later. Give it back too late and you waste memory. Give it back too early, or twice, and the program crashes or leaks secrets.

Some languages leave this to you, and people get it wrong. Others, like JavaScript, run a garbage collector that keeps checking what's still in use. Rust has a third answer: three rules that the compiler checks.

- Every value has one owner: a variable.
- There is only one owner at a time.
- When the owner goes out of scope, the value is cleaned up.

## Scope

A scope is usually a pair of `{ }`. A variable lives from its `let` until the closing brace.

```rust
fn main() {
    let outside = String::from("still here");
    {
        let inside = String::from("short life");
        println!("{inside}");
    } // `inside` is cleaned up right here

    println!("{outside}");
} // and `outside` here
```
```output
short life
still here
```

`String` is text that your program owns and can change. `String::from("...")` makes one. The plain `"..."` you've used so far is `&str`, text that's built into the program. More on that in a later lesson.

## Moving

Look at what happens when you give a `String` to another variable:

```rust fails
fn main() {
    let first = String::from("jollof rice");
    let second = first;
    println!("{first}");
    println!("{second}");
}
```
```output
error[E0382]: borrow of moved value: `first`
```

There's only one piece of text, and it can only have one owner. `let second = first;` moves it: `second` is the owner now, and `first` can't be used any more.

```text
let first = String::from("jollof rice");

    first ───────► "jollof rice"

let second = first;

    first   (empty, can't be used)
    second ──────► "jollof rice"
```

If both stayed valid, both would try to clean up the same text at the end. The move makes that impossible.

## Functions take ownership too

Passing a value to a function moves it, exactly like `let`. Returning a value moves it back out.

```rust
fn eat(food: String) {
    println!("Eating {food}");
} // `food` is cleaned up here

fn cook(dish: &str) -> String {
    let plate = String::from(dish);
    plate // moves out to whoever called
}

fn main() {
    let lunch = cook("beans");
    eat(lunch);
    // eat(lunch); // error: it's already been eaten
}
```
```output
Eating beans
```

## Making a real copy

If you truly need two, ask for a copy with `.clone()`. Each variable then owns its own text.

```rust
fn main() {
    let original = String::from("notes");
    let backup = original.clone();
    println!("{original} and {backup}");
}
```
```output
notes and notes
```

Copying takes time and memory, so Rust never does it behind your back. Seeing `clone` in code tells you it's happening.

## Small values are simply copied

Numbers, `bool`, `char`, and tuples or arrays of them, are so small that copying is as cheap as moving. Rust copies them, and the original stays usable. These types are called `Copy`.

```rust
fn main() {
    let a = 5;
    let b = a;
    println!("{a} {b}"); // both fine
}
```
```output
5 5
```

> **Common mistakes.** Adding `.clone()` everywhere to silence errors. It works, but often you don't need a second copy. You only want to let a function look at the value, and that's the next lesson: borrowing.

? After `let b = a;`, can you still use `a`?
= It depends on the type. If `a` is a number, yes, it was copied. If it's a `String`, no, it was moved.

? Who cleans up a `String` that you passed into a function?
= The function, when its parameter goes out of scope, unless it returns the `String` or passes it on.

# Exercise: Fix the move

`announce` takes ownership of the name, so using `name` afterwards is an error. Change `main` so the program compiles and prints:

```text
Welcome, Zainab
Your name has 6 letters
```

Don't change `announce`.

hint: `announce` needs its own copy of the name.
hint: `announce(name.clone());`

```start broken
fn announce(name: String) {
    println!("Welcome, {name}");
}

fn main() {
    let name = String::from("Zainab");
    announce(name);
    println!("Your name has {} letters", name.len());
}
```
```solution
fn announce(name: String) {
    println!("Welcome, {name}");
}

fn main() {
    let name = String::from("Zainab");
    announce(name.clone());
    println!("Your name has {} letters", name.len());
}
```
```prints
Welcome, Zainab
Your name has 6 letters
```

# Exercise: Take it and give it back

`shout` takes ownership of some text, adds `"!"` to the end, and gives the text back. You add to a `String` with `text.push_str("!")`, and the parameter must be `mut` for that.

hint: Write `mut` before the parameter's name: `fn shout(mut text: String)`.
hint: The last line is just `text`, which moves it out to the caller.

```start
fn shout(text: String) -> String {
    todo!()
}

fn main() {
    let word = String::from("goal");
    let word = shout(word);
    println!("{word}");
}
```
```solution
fn shout(mut text: String) -> String {
    text.push_str("!");
    text
}

fn main() {
    let word = String::from("goal");
    let word = shout(word);
    println!("{word}");
}
```
```check
adds the mark: shout(String::from("goal")) => "goal!"
works twice: shout(shout(String::from("wow"))) => "wow!!"
works on empty text: shout(String::new()) => "!"
```

# Exercise: Who is longer?

Take ownership of two texts and return the longer one. If they are the same length, return the first. The other one is cleaned up for you.

hint: `a.len()` gives the length and doesn't move `a`.
hint: `if b.len() > a.len() { b } else { a }`

```start
fn longer(a: String, b: String) -> String {
    todo!()
}

fn main() {
    let winner = longer(String::from("yam"), String::from("plantain"));
    println!("{winner}");
}
```
```solution
fn longer(a: String, b: String) -> String {
    if b.len() > a.len() { b } else { a }
}

fn main() {
    let winner = longer(String::from("yam"), String::from("plantain"));
    println!("{winner}");
}
```
```check
the second is longer: longer(String::from("yam"), String::from("plantain")) => "plantain"
the first is longer: longer(String::from("cassava"), String::from("egg")) => "cassava"
a tie gives the first: longer(String::from("one"), String::from("two")) => "one"
```
