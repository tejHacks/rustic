# When there may be nothing
stage: Choices and errors
learn: Use `Option` for a value that may be missing
learn: Get the value out safely, in four ways
learn: Leave early with `?`
react: The safe version of `null` and `undefined`. There's no `?.` to forget, because the type won't let you use the value until you've checked.

Search a list for a name that isn't there. What should the answer be? Many languages give `null`, and if you forget to check it, the program crashes. The inventor of null called it his billion-dollar mistake.

Rust has no null. When there may be nothing, the type says so: `Option`. It's an ordinary enum with two variants, so you know how it works already.

```text
enum Option<T> {
    Some(T),   there is a value, and here it is
    None,      there isn't
}

T stands for any type: Option<i32>, Option<String>...
```

```rust
fn first_even(numbers: &[i32]) -> Option<i32> {
    for n in numbers {
        if n % 2 == 0 {
            return Some(*n);
        }
    }
    None
}

fn main() {
    println!("{:?}", first_even(&[3, 8, 5]));
    println!("{:?}", first_even(&[3, 5]));
}
```
```output
Some(8)
None
```

## You must open the box

An `Option<i32>` is not an `i32`. Think of a closed box that may be empty. You can't add a box to a number:

```rust fails
fn main() {
    let maybe: Option<i32> = Some(5);
    println!("{}", maybe + 1);
}
```
```output
error[E0369]: cannot add `{integer}` to `Option<i32>`
```

Here are the four usual ways to open it. Choose by what should happen when it's empty.

```rust
fn main() {
    let found: Option<i32> = Some(5);
    let missing: Option<i32> = None;

    // 1. Handle both cases
    match found {
        Some(n) => println!("got {n}"),
        None => println!("nothing"),
    }

    // 2. Only act if there's a value
    if let Some(n) = found {
        println!("still {n}");
    }

    // 3. Use a value of your own when it's empty
    println!("{}", missing.unwrap_or(0));

    // 4. Get the value or leave, then carry on normally
    let Some(n) = found else {
        return;
    };
    println!("{}", n + 1);
}
```
```output
got 5
still 5
0
6
```

There's a fifth way, `.unwrap()`, which stops the whole program if it's empty. It's fine in quick experiments. In real code, avoid it.

## Where you'll meet it

Lots of everyday functions return an `Option`, because their answer may not exist.

```rust
fn main() {
    let names = vec!["Ada", "Bayo"];
    println!("{:?}", names.get(0)); // safe version of names[0]
    println!("{:?}", names.get(9)); // names[9] would stop the program
    println!("{:?}", "hello".find('l')); // position of the first match
    println!("{:?}", "a=1".split_once('=')); // both sides
    println!("{:?}", [4, 9, 2].iter().max());
}
```
```output
Some("Ada")
None
Some(2)
Some(("a", "1"))
Some(9)
```

## Working on the inside

`.map(...)` changes the value inside, and does nothing when it's empty. The `|n| n * 2` part is a small function without a name, called a closure. It has its own lesson later. Read it as "take `n`, give back `n * 2`".

`?` is for functions that return an `Option` themselves. It opens the box, or returns `None` from the function at once.

```rust
fn initial(name: &str) -> Option<char> {
    let first = name.chars().next()?; // empty name: return None here
    Some(first.to_ascii_uppercase())
}

fn main() {
    println!("{:?}", Some(21).map(|n| n * 2));
    println!("{:?}", initial("zuri"));
    println!("{:?}", initial(""));
}
```
```output
Some(42)
Some('Z')
None
```

> **Common mistakes.** Returning a special number like `-1` for "not found". Someone will do sums with it. Return `None`. Also, forgetting to wrap the answer: the function needs `Some(n)`, not `n`.

? What does `None.unwrap_or(10)` give? And `Some(3).unwrap_or(10)`?
= `10` and `3`. The value you pass is only used when it's empty.

? When should a function return `Option`?
= When "there isn't one" is a normal answer: searching, taking the first or biggest item, looking something up.

# Exercise: Find the biggest

Return the biggest number in the list, or `None` if the list is empty. Do it with a loop, not with `.max()`.

hint: Start with `let mut biggest = *numbers.first()?;`. If the list is empty, `?` returns `None` for you.
hint: Loop over the numbers, and when one is bigger, remember it. End with `Some(biggest)`.

```start
fn biggest(numbers: &[i32]) -> Option<i32> {
    todo!()
}

fn main() {
    println!("{:?}", biggest(&[4, 9, 2]));
    println!("{:?}", biggest(&[]));
}
```
```solution
fn biggest(numbers: &[i32]) -> Option<i32> {
    let mut biggest = *numbers.first()?;
    for &n in numbers {
        if n > biggest {
            biggest = n;
        }
    }
    Some(biggest)
}

fn main() {
    println!("{:?}", biggest(&[4, 9, 2]));
    println!("{:?}", biggest(&[]));
}
```
```check
finds the biggest: biggest(&[4, 9, 2]) => Some(9)
all negative: biggest(&[-5, -2, -9]) => Some(-2)
one number: biggest(&[7]) => Some(7)
an empty list: biggest(&[]) => None
```

# Exercise: Safe average

Return the average of the scores as an `f64`, or `None` when there aren't any, because dividing by zero has no answer.

hint: Check `scores.is_empty()` first and return `None`.
hint: Add them up in a loop, then `Some(sum as f64 / scores.len() as f64)`.

```start
fn average(scores: &[u32]) -> Option<f64> {
    todo!()
}

fn main() {
    match average(&[70, 80, 95]) {
        Some(a) => println!("average {a:.1}"),
        None => println!("no scores yet"),
    }
}
```
```solution
fn average(scores: &[u32]) -> Option<f64> {
    if scores.is_empty() {
        return None;
    }
    let mut sum = 0;
    for score in scores {
        sum += score;
    }
    Some(sum as f64 / scores.len() as f64)
}

fn main() {
    match average(&[70, 80, 95]) {
        Some(a) => println!("average {a:.1}"),
        None => println!("no scores yet"),
    }
}
```
```check
a normal average: average(&[70, 80, 90]) => Some(80.0)
not a whole number: average(&[1, 2]) => Some(1.5)
no scores: average(&[]) => None
```

# Exercise: A contact's email

Not every contact has an email. Write two functions:

- `find` returns the contact with that name, borrowed from the list, or `None`.
- `email_domain` returns the part after the `@` for the contact with that name. It's `None` if there's no such contact, or no email, or no `@` in it.

hint: In `find`, loop over `contacts` and `return Some(contact)` when the name matches.
hint: `let contact = find(contacts, name)?;` then `let email = contact.email.as_ref()?;`. The `as_ref` borrows what's inside the `Option` and leaves it where it is.
hint: `email.split_once('@')?` gives both sides as a tuple.

```start
struct Contact {
    name: String,
    email: Option<String>,
}

fn find<'a>(contacts: &'a [Contact], name: &str) -> Option<&'a Contact> {
    // <'a> says the answer is borrowed from the list. More on that later.
    todo!()
}

fn email_domain(contacts: &[Contact], name: &str) -> Option<String> {
    todo!()
}

fn people() -> Vec<Contact> {
    vec![
        Contact { name: "Ada".into(), email: Some("ada@example.com".into()) },
        Contact { name: "Bayo".into(), email: None },
        Contact { name: "Chi".into(), email: Some("not an email".into()) },
    ]
}

fn main() {
    for name in ["Ada", "Bayo", "Chi", "Dele"] {
        println!("{name}: {:?}", email_domain(&people(), name));
    }
}
```
```solution
struct Contact {
    name: String,
    email: Option<String>,
}

fn find<'a>(contacts: &'a [Contact], name: &str) -> Option<&'a Contact> {
    for contact in contacts {
        if contact.name == name {
            return Some(contact);
        }
    }
    None
}

fn email_domain(contacts: &[Contact], name: &str) -> Option<String> {
    let contact = find(contacts, name)?;
    let email = contact.email.as_ref()?;
    let (_, domain) = email.split_once('@')?;
    Some(domain.to_string())
}

fn people() -> Vec<Contact> {
    vec![
        Contact { name: "Ada".into(), email: Some("ada@example.com".into()) },
        Contact { name: "Bayo".into(), email: None },
        Contact { name: "Chi".into(), email: Some("not an email".into()) },
    ]
}

fn main() {
    for name in ["Ada", "Bayo", "Chi", "Dele"] {
        println!("{name}: {:?}", email_domain(&people(), name));
    }
}
```
```check
finds a contact: find(&people(), "Bayo").is_some() => true
no such contact: find(&people(), "Dele").is_none() => true
gets the domain: email_domain(&people(), "Ada") => Some("example.com".to_string())
no email: email_domain(&people(), "Bayo") => None
no @ in it: email_domain(&people(), "Chi") => None
unknown person: email_domain(&people(), "Dele") => None
```
