# Text and slices
stage: Owning data
learn: Choose between `String` and `&str`
learn: Search, cut, clean and build text
learn: Work with part of a list, using slices
react: `&str` is like a read-only view of a string prop, and `String` is one you own and can build up.

Rust has two main text types, and that confuses everyone at first. You now know enough to see why: one owns its text, and the other borrows it.

- `String` owns its text. It can grow and change. Use it to build or keep text.
- `&str` borrows text that lives somewhere else. It can only look. Use it for function inputs.

```rust
fn greet(name: &str) -> String {
    format!("Hello, {name}")
}

fn main() {
    let owned: String = String::from("Kemi");
    let borrowed: &str = "Dayo"; // text in quotes is already a &str

    println!("{}", greet(&owned)); // &String works as &str
    println!("{}", greet(borrowed));
}
```
```output
Hello, Kemi
Hello, Dayo
```

That's why `&str` is the better parameter type: it accepts both. `format!` works like `println!`, but it gives you the text as a `String` instead of printing it.

## Building text

```rust
fn main() {
    let mut menu = String::new();
    menu.push_str("rice"); // add text
    menu.push(','); // add one character
    menu += " beans"; // the short way
    println!("{menu}");

    let shout = menu.to_uppercase(); // makes a new String
    println!("{shout}");

    let owned: String = "from quotes".to_string(); // &str to String
    println!("{owned}");
}
```
```output
rice, beans
RICE, BEANS
from quotes
```

## Useful things to ask text

```rust
fn main() {
    let line = "  Ada Lovelace, 36  ";
    let clean = line.trim(); // spaces at both ends gone
    println!("[{clean}]");

    println!("{}", clean.contains("Love"));
    println!("{}", clean.starts_with("Bola"));
    println!("{}", clean.replace(",", " is"));

    for word in clean.split_whitespace() {
        println!("- {word}");
    }
}
```
```output
[Ada Lovelace, 36]
true
false
Ada Lovelace is 36
- Ada
- Lovelace,
- 36
```

## Letters and bytes aren't the same

`.len()` counts bytes, not letters. English letters take one byte each, but `é`, `₦` and emoji take more. When you care about letters, use `.chars()`.

```rust
fn main() {
    let price = "₦500";
    println!("{} bytes", price.len());
    println!("{} characters", price.chars().count());

    let first = price.chars().next(); // the first one, if there is one
    println!("{first:?}");

    let backwards: String = "Lagos".chars().rev().collect();
    println!("{backwards}");
}
```
```output
6 bytes
4 characters
Some('₦')
sogaL
```

`collect` gathers the characters back into a `String`. The `Some(...)` you see printed is how Rust says "there was one". You'll meet it properly soon.

This is also why `text[0]` isn't allowed. Rust can't know if you want the first byte or the first letter, so it makes you choose.

## Slices: part of something

A slice borrows a stretch of something, without copying. `&text[0..5]` is the bytes from 0 up to, but not including, 5. It works for lists as well, where the type is `&[i32]`.

```rust
fn total(numbers: &[i32]) -> i32 {
    let mut sum = 0;
    for n in numbers {
        sum += n;
    }
    sum
}

fn main() {
    let word = "database";
    println!("{} + {}", &word[..4], &word[4..]); // from the start, to the end

    let sales = [10, 20, 30, 40];
    println!("all: {}", total(&sales));
    println!("last two: {}", total(&sales[2..]));
}
```
```output
data + base
all: 100
last two: 70
```

> **Common mistakes.** Taking `&String` or `&Vec<i32>` as a parameter when `&str` or `&[i32]` accepts more. Cutting text in the middle of a character, like `&"₦500"[..1]`, which stops the program.

? You're writing a function that only reads a name. Which parameter type?
= `&str`. It works with a `String` (`&name`) and with text in quotes.

? What does `"  hi ".trim().len()` give?
= `2`. `trim` removes the spaces at the ends, which leaves `hi`.

# Exercise: Make initials

Turn a full name into initials. `"ada king lovelace"` becomes `"AKL"`.

Go through the words, take the first character of each, make it a capital and add it to a new `String`.

hint: `for word in name.split_whitespace()` and then `for c in word.chars().take(1)` gives the first character.
hint: `c.to_ascii_uppercase()` gives the capital, and `result.push(...)` adds it.

```start
fn initials(name: &str) -> String {
    todo!()
}

fn main() {
    println!("{}", initials("ada king lovelace"));
}
```
```solution
fn initials(name: &str) -> String {
    let mut result = String::new();
    for word in name.split_whitespace() {
        for c in word.chars().take(1) {
            result.push(c.to_ascii_uppercase());
        }
    }
    result
}

fn main() {
    println!("{}", initials("ada king lovelace"));
}
```
```check
three names: initials("ada king lovelace") => "AKL"
already capitals: initials("Wole Soyinka") => "WS"
extra spaces don't matter: initials("  bola   ige ") => "BI"
no name: initials("") => ""
```

# Exercise: Is it a palindrome?

A palindrome reads the same backwards, like `level`. Ignore capital letters and spaces, so `"Never odd or even"` counts too.

First make a clean version of the text, then compare it with its reverse.

hint: `text.to_lowercase().replace(" ", "")` cleans it up.
hint: `clean.chars().rev().collect::<String>()` is the reverse. The `::<String>` says what to collect into.

```start
fn is_palindrome(text: &str) -> bool {
    todo!()
}

fn main() {
    println!("{}", is_palindrome("Never odd or even"));
}
```
```solution
fn is_palindrome(text: &str) -> bool {
    let clean = text.to_lowercase().replace(" ", "");
    let backwards = clean.chars().rev().collect::<String>();
    clean == backwards
}

fn main() {
    println!("{}", is_palindrome("Never odd or even"));
}
```
```check
a simple one: is_palindrome("level") => true
not one: is_palindrome("rust") => false
capitals don't matter: is_palindrome("Madam") => true
spaces don't matter: is_palindrome("Never odd or even") => true
```

# Exercise: Hide a card number

Show only the last four digits of a card number, with a `*` for each one before them. `"5061234567891234"` becomes `"************1234"`. If the text has four characters or fewer, return it unchanged.

You can assume it's all digits, so one character is one byte.

hint: `let hidden = number.len() - 4;` but check the length first, or it goes below zero.
hint: `"*".repeat(hidden)` makes the stars, and `&number[hidden..]` is the end.

```start
fn mask(number: &str) -> String {
    todo!()
}

fn main() {
    println!("{}", mask("5061234567891234"));
}
```
```solution
fn mask(number: &str) -> String {
    if number.len() <= 4 {
        return number.to_string();
    }
    let hidden = number.len() - 4;
    format!("{}{}", "*".repeat(hidden), &number[hidden..])
}

fn main() {
    println!("{}", mask("5061234567891234"));
}
```
```check
a full card number: mask("5061234567891234") => "************1234"
one digit hidden: mask("12345") => "*2345"
too short to hide: mask("1234") => "1234"
empty: mask("") => ""
```

# Exercise: The longest streak

You record each day's sales. Return the biggest total of any three days in a row. For `[1, 5, 2, 9, 1]` that's `5 + 2 + 9 = 16`. With fewer than three days, return 0.

`numbers.windows(3)` gives you every slice of three neighbours, one after another.

hint: Keep the best total so far in a `mut` variable that starts at 0.
hint: `for w in sales.windows(3)` and then `let sum = w[0] + w[1] + w[2];`

```start
fn best_three(sales: &[u32]) -> u32 {
    todo!()
}

fn main() {
    println!("{}", best_three(&[1, 5, 2, 9, 1]));
}
```
```solution
fn best_three(sales: &[u32]) -> u32 {
    let mut best = 0;
    for w in sales.windows(3) {
        let sum = w[0] + w[1] + w[2];
        if sum > best {
            best = sum;
        }
    }
    best
}

fn main() {
    println!("{}", best_three(&[1, 5, 2, 9, 1]));
}
```
```check
in the middle: best_three(&[1, 5, 2, 9, 1]) => 16
at the end: best_three(&[1, 1, 1, 7, 8]) => 16
exactly three days: best_three(&[2, 2, 2]) => 6
too few days: best_three(&[50, 50]) => 0
```
