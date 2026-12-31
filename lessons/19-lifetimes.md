# Lifetimes
stage: Reusable code
learn: Read what `'a` means in a function
learn: Know when you have to write it
learn: Store borrowed data in a struct
react: Think of a stale ref to an unmounted element. Lifetimes let the compiler prove that a reference never outlives what it points to.

Every reference points at something that somebody owns. If the owner goes away first, the reference points at nothing. Rust refuses to compile that:

```rust fails
fn main() {
    let result;
    {
        let inner = String::from("short life");
        result = &inner;
    }
    println!("{result}");
}
```
```output
error[E0597]: `inner` does not live long enough
```

The stretch of code where a reference is valid is called its lifetime. The compiler works lifetimes out by itself almost everywhere. You've written dozens of references without thinking about it.

## The one case it can't guess

This function returns one of its two inputs. Which one? That depends on the text, so the compiler can't tell what the result is borrowed from.

```rust fails
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("yam", "plantain"));
}
```
```output
error[E0106]: missing lifetime specifier
```

You answer with a lifetime name. They start with `'` and are usually called `'a`, which you can say as "tick a".

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let first = String::from("a long sentence");
    {
        let second = String::from("short");
        println!("{}", longest(&first, &second));
    }
}
```
```output
a long sentence
```

Read it as: "the result is borrowed from `a` or `b`, so it's only valid while both are". Nothing lives longer because of `'a`. It's a label that describes what is already true, so that callers can be checked.

## When only one input matters

If the result always comes from one input, only that one needs the label. This lets the other go away sooner.

```rust
/// The rest of the text after a word. Borrowed from `text`, never from `word`.
fn after<'a>(text: &'a str, word: &str) -> &'a str {
    match text.find(word) {
        Some(at) => &text[at + word.len()..],
        None => "",
    }
}

fn main() {
    let line = String::from("name: Halima");
    let value = {
        let label = String::from("name: ");
        after(&line, &label)
    }; // label is gone, and that's fine
    println!("{value}");
}
```
```output
Halima
```

## Why you rarely write them

With just one reference going in, the result can only come from that one, so Rust fills it in for you. In a method, it assumes the result comes from `self`. Those two rules cover most code.

## Structs that borrow

A struct can hold a reference if you give it a lifetime. It means "this struct can't outlive the text it points to".

```rust
struct Highlight<'t> {
    part: &'t str,
}

impl<'t> Highlight<'t> {
    fn find(text: &'t str, word: &str) -> Option<Highlight<'t>> {
        let start = text.find(word)?;
        Some(Highlight { part: &text[start..start + word.len()] })
    }
}

fn main() {
    let page = String::from("Rust is fun to learn");
    if let Some(found) = Highlight::find(&page, "fun") {
        println!("found {}", found.part);
    }
}
```
```output
found fun
```

This avoids copying, which matters for big files. But when you're learning, or when it gets complicated, let the struct own a `String`. It's simpler, and usually fast enough.

`'static` is a special lifetime that means "for the whole program". Text in quotes has it.

> **Common mistakes.** Trying to return a reference to something made inside the function. It's cleaned up when the function ends, and no label can save it. Return the value itself, such as a `String`.

? Does `'a` make a value live longer?
= No. It only describes how long references are valid, so the compiler can check them.

? Does `fn first_word(text: &str) -> &str` need `'a`?
= No. There's one reference going in, so the result must be borrowed from it.

# Exercise: The first match

Return the first word that starts with `prefix`, or an empty `""`. The signature doesn't compile, because Rust can't tell whether the result is borrowed from `text` or `prefix`. Add the lifetime to the right places, then write the body.

hint: The result always comes from `text`, so `prefix` doesn't need the label.
hint: `fn first_with<'a>(text: &'a str, prefix: &str) -> &'a str`

```start broken
fn first_with(text: &str, prefix: &str) -> &str {
    todo!()
}

fn main() {
    println!("{}", first_with("send money to Musa", "m"));
}
```
```solution
fn first_with<'a>(text: &'a str, prefix: &str) -> &'a str {
    for word in text.split_whitespace() {
        if word.starts_with(prefix) {
            return word;
        }
    }
    ""
}

fn main() {
    println!("{}", first_with("send money to Musa", "m"));
}
```
```check
finds the word: first_with("send money to Musa", "m") => "money"
capitals matter: first_with("send money to Musa", "M") => "Musa"
nothing found: first_with("send money", "z") => ""
the prefix can go away first: { let text = String::from("red blue"); let found = { let p = String::from("bl"); first_with(&text, &p) }; found.to_string() } => "blue"
```

# Exercise: Split a full name

`Name` borrows its two parts from the full text, without copying. Add the missing lifetimes to the struct and the `impl`, then write `parse`. If there's no space, the last name is `""`.

hint: `struct Name<'t> { first: &'t str, last: &'t str }`
hint: `impl<'t> Name<'t> { fn parse(full: &'t str) -> Name<'t> { ... } }`
hint: `full.split_once(' ')` gives both sides in an `Option`. `.unwrap_or((full, ""))` covers the case with no space.

```start broken
struct Name {
    first: &str,
    last: &str,
}

impl Name {
    fn parse(full: &str) -> Name {
        todo!()
    }
}

fn main() {
    let text = String::from("Aisha Bello");
    let name = Name::parse(&text);
    println!("{}, {}", name.last, name.first);
}
```
```solution
struct Name<'t> {
    first: &'t str,
    last: &'t str,
}

impl<'t> Name<'t> {
    fn parse(full: &'t str) -> Name<'t> {
        let (first, last) = full.split_once(' ').unwrap_or((full, ""));
        Name { first, last }
    }
}

fn main() {
    let text = String::from("Aisha Bello");
    let name = Name::parse(&text);
    println!("{}, {}", name.last, name.first);
}
```
```check
two names: { let n = Name::parse("Aisha Bello"); (n.first, n.last) } => ("Aisha", "Bello")
one name: { let n = Name::parse("Asake"); (n.first, n.last) } => ("Asake", "")
three names: { let n = Name::parse("Ada King Lovelace"); (n.first, n.last) } => ("Ada", "King Lovelace")
```

# Exercise: Return it, don't lend it

This function tries to return a reference to text it made itself. That text is gone when the function ends, so no lifetime can fix it. Change the return type instead, so the caller owns the result.

`badge("ada", 7)` should give `"ADA-007"`.

hint: What owns text? Return that type, and drop the `&` on the last line.
hint: `fn badge(name: &str, number: u32) -> String`

```start broken
fn badge(name: &str, number: u32) -> &str {
    let text = format!("{}-{:03}", name.to_uppercase(), number);
    &text
}

fn main() {
    println!("{}", badge("ada", 7));
}
```
```solution
fn badge(name: &str, number: u32) -> String {
    format!("{}-{:03}", name.to_uppercase(), number)
}

fn main() {
    println!("{}", badge("ada", 7));
}
```
```check
makes a badge: badge("ada", 7) => "ADA-007"
big numbers: badge("Obi", 1234) => "OBI-1234"
```
