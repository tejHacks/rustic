# Hello, world
stage: Basics
learn: Write and run a complete Rust program
learn: Print text, and put values inside it
learn: Read a compiler error and fix it
react: `main` is like the call that mounts your `<App />`. It's where everything starts.

A program is a list of instructions. In Rust, those instructions live inside functions, and the computer always starts with the function called `main`. No `main`, no program.

Here is the smallest useful one. Press **Run it** to open it in the editor and run it for real.

```rust
fn main() {
    println!("Hello, world!");
}
```
```output
Hello, world!
```

## What each piece means

- `fn` is short for function. It says "I'm about to define one".
- `main` is its name. The `()` is where inputs would go. `main` has none.
- `{` and `}` hold the instructions. Everything between them belongs to `main`.
- `println!` prints a line of text to the screen, then moves to the next line.
- `"Hello, world!"` is the text. Text always goes between double quotes.
- `;` ends an instruction, like a full stop ends a sentence.

The `!` in `println!` means it's a macro, which is code that writes code for you. For now, just remember that printing needs the `!`.

## Printing values

Text that never changes isn't very useful. Put `{}` in the text, and Rust replaces it with the value that comes after the comma. With more than one `{}`, they are filled in order.

```rust
fn main() {
    println!("2 + 2 = {}", 2 + 2);
    println!("{} is {} years old", "Ada", 36);

    let city = "Lagos";
    println!("I live in {city}");
}
```
```output
2 + 2 = 4
Ada is 36 years old
I live in Lagos
```

The last two lines give a value a name with `let`, then put that name straight inside the braces. You'll see `let` properly in the next lesson.

## Several lines, and comments

Each `println!` makes one line. An empty `println!()` prints a blank line. Anything after `//` is a comment: a note for people, which Rust skips.

```rust
fn main() {
    // A small menu
    println!("MENU");
    println!();
    println!("1. Rice");
    println!("2. Beans"); // comments can go here too
}
```
```output
MENU

1. Rice
2. Beans
```

## When something is wrong

Rust checks your whole program before it runs. If something is wrong, nothing runs, and you get a message instead. This program forgets the `!`:

```rust fails
fn main() {
    println("Hello");
}
```
```output
error[E0423]: cannot find function `println` in this scope
```

Read errors from the top. The first line says what is wrong, the `-->` line says where, and there's often a `help:` line with the fix. Open this one in the editor, run it, and find all three.

> **Common mistakes.** Forgetting the `;` at the end of a line, forgetting a closing `"`, and writing `Println!` with a capital P. Rust cares about capital letters.

? What does `println!("{} and {}", "salt", "pepper");` print?
= `salt and pepper`. The first `{}` takes the first value and the second takes the second.

? Your program has an error on the last line. Do the lines above it still run?
= No. Rust compiles the whole program first. If any part doesn't compile, nothing runs.

# Exercise: Introduce yourself

Make the program print exactly these two lines, in this order:

```text
My name is Ada
I am learning Rust
```

The first line is done for you.

hint: You need one more `println!`, on its own line, before the closing `}`.
hint: The text has to match exactly, including capital letters. There's no full stop at the end.

```start
fn main() {
    println!("My name is Ada");
}
```
```solution
fn main() {
    println!("My name is Ada");
    println!("I am learning Rust");
}
```
```prints
My name is Ada
I am learning Rust
```

# Exercise: Let Rust do the maths

A bag of rice has 50 cups, and you buy 12 bags. Print this line, but let Rust work out the number with `50 * 12` instead of typing 600 yourself:

```text
12 bags have 600 cups
```

hint: Put `{}` where the number should go.
hint: After the text, add a comma and then the sum: `50 * 12`.

```start
fn main() {
    println!("12 bags have ? cups");
}
```
```solution
fn main() {
    println!("12 bags have {} cups", 50 * 12);
}
```
```prints
12 bags have 600 cups
```

# Exercise: Fix the broken program

This program has three mistakes, so it doesn't compile. Run it, read the first error, fix that one, and run it again until it works. Fixing one error at a time is how everyone does it.

It should print:

```text
Good morning
Today is Monday
Bye
```

hint: Look at the end of each line. Is anything missing?
hint: The three mistakes are a missing `!`, a missing `"` and a missing `;`.

```start broken
fn main() {
    println("Good morning");
    println!("Today is {}", "Monday)
    println!("Bye");
}
```
```solution
fn main() {
    println!("Good morning");
    println!("Today is {}", "Monday");
    println!("Bye");
}
```
```prints
Good morning
Today is Monday
Bye
```
