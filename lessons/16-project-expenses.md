# Project: Expense tracker
stage: Choices and errors
learn: Turn what a person types into data you can trust
learn: Give clear errors instead of crashing
learn: Combine enums, `Option`, `Result`, `Vec` and `HashMap`

You'll build an expense tracker that understands typed commands, like this:

```text
add 1500 food lunch with Tola
add 700 transport
total
total food
undo
```

Every line may be nonsense, and the program must never crash. This is what real programs do all day: take messy input, check it once at the edge, and work with clean data inside.

## The design

```text
"add 1500 food lunch"
        │  parse: text → Command, or an error
        ▼
Command::Add { amount: 1500, category: "food", note: "lunch" }
        │  run: changes the tracker, gives a reply
        ▼
"added 1500 to food"
```

Splitting it in two is the important idea. `parse` knows about text and nothing about money. `run` knows about expenses and nothing about text. Each is easy to check on its own.

## The rules for parse

- `add AMOUNT CATEGORY NOTE...` The note is optional and may have several words.
- `total` for everything, or `total CATEGORY` for one category.
- `undo` removes the last expense.
- Errors: `"missing amount"`, `"bad amount: abc"`, `"missing category"`, and `"unknown command: xyz"`. An empty line gives `"unknown command: "`.

## A tool you'll want

`splitn` and friends work, but going word by word is easier. `.next()` takes the next word, as an `Option`:

```rust
fn main() {
    let mut words = "add 1500 food lunch with Tola".split_whitespace();
    println!("{:?}", words.next());
    println!("{:?}", words.next());
    println!("{:?}", words.next());

    let rest: Vec<&str> = words.collect(); // whatever is left
    println!("{:?}", rest.join(" "));
}
```
```output
Some("add")
Some("1500")
Some("food")
"lunch with Tola"
```

? Why turn text into a `Command` first, instead of acting on the words directly?
= After `parse` succeeds, the rest of the program can't meet a bad amount or a missing category. All the checking happens in one place.

# Exercise: Build the tracker

Write `parse` first. Its checks come first too. Then do the methods. The replies from `run` must be exactly:

- after `add`: `"added 1500 to food"`
- after `total`: just the number, like `"2200"`
- after `undo`: `"removed 700 from transport"`, or the error `"nothing to undo"`

hint: In `parse`: `match words.next().unwrap_or("") { "add" => { ... } "total" => ..., "undo" => ..., other => Err(...) }`
hint: The amount: `let text = words.next().ok_or("missing amount")?;` then `text.parse().map_err(|_| format!("bad amount: {text}"))?`
hint: `Total` holds an `Option<String>`: `words.next().map(|w| w.to_string())`.
hint: For `undo`, `self.expenses.pop()` takes the last one off and gives an `Option`.

```start
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
enum Command {
    Add { amount: u32, category: String, note: String },
    Total(Option<String>),
    Undo,
}

#[derive(Debug)]
struct Expense {
    amount: u32,
    category: String,
    note: String,
}

struct Tracker {
    expenses: Vec<Expense>,
}

fn parse(line: &str) -> Result<Command, String> {
    let mut words = line.split_whitespace();
    todo!()
}

impl Tracker {
    fn new() -> Tracker {
        Tracker { expenses: Vec::new() }
    }

    /// The sum of one category, or of everything for `None`.
    fn total(&self, category: Option<&str>) -> u32 {
        todo!()
    }

    /// How much went to each category.
    fn by_category(&self) -> HashMap<String, u32> {
        todo!()
    }

    /// Understands one line, does it, and replies.
    fn run(&mut self, line: &str) -> Result<String, String> {
        todo!()
    }
}

fn main() {
    let mut tracker = Tracker::new();
    let lines = ["add 1500 food lunch with Tola", "add 700 transport", "total", "add lots food", "undo", "total food", "dance"];
    for line in lines {
        match tracker.run(line) {
            Ok(reply) => println!("{line} -> {reply}"),
            Err(problem) => println!("{line} -> sorry, {problem}"),
        }
    }
    println!("{:?}", tracker.by_category());
    println!("{:?}", tracker.expenses[0].note);
}
```
```solution
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
enum Command {
    Add { amount: u32, category: String, note: String },
    Total(Option<String>),
    Undo,
}

#[derive(Debug)]
struct Expense {
    amount: u32,
    category: String,
    note: String,
}

struct Tracker {
    expenses: Vec<Expense>,
}

fn parse(line: &str) -> Result<Command, String> {
    let mut words = line.split_whitespace();
    match words.next().unwrap_or("") {
        "add" => {
            let text = words.next().ok_or("missing amount")?;
            let amount = text.parse().map_err(|_| format!("bad amount: {text}"))?;
            let category = words.next().ok_or("missing category")?.to_string();
            let note = words.collect::<Vec<&str>>().join(" ");
            Ok(Command::Add { amount, category, note })
        }
        "total" => Ok(Command::Total(words.next().map(|w| w.to_string()))),
        "undo" => Ok(Command::Undo),
        other => Err(format!("unknown command: {other}")),
    }
}

impl Tracker {
    fn new() -> Tracker {
        Tracker { expenses: Vec::new() }
    }

    /// The sum of one category, or of everything for `None`.
    fn total(&self, category: Option<&str>) -> u32 {
        let mut sum = 0;
        for expense in &self.expenses {
            if category.is_none() || category == Some(expense.category.as_str()) {
                sum += expense.amount;
            }
        }
        sum
    }

    /// How much went to each category.
    fn by_category(&self) -> HashMap<String, u32> {
        let mut totals = HashMap::new();
        for expense in &self.expenses {
            *totals.entry(expense.category.clone()).or_insert(0) += expense.amount;
        }
        totals
    }

    /// Understands one line, does it, and replies.
    fn run(&mut self, line: &str) -> Result<String, String> {
        match parse(line)? {
            Command::Add { amount, category, note } => {
                let reply = format!("added {amount} to {category}");
                self.expenses.push(Expense { amount, category, note });
                Ok(reply)
            }
            Command::Total(category) => Ok(self.total(category.as_deref()).to_string()),
            Command::Undo => {
                let expense = self.expenses.pop().ok_or("nothing to undo")?;
                Ok(format!("removed {} from {}", expense.amount, expense.category))
            }
        }
    }
}

fn main() {
    let mut tracker = Tracker::new();
    let lines = ["add 1500 food lunch with Tola", "add 700 transport", "total", "add lots food", "undo", "total food", "dance"];
    for line in lines {
        match tracker.run(line) {
            Ok(reply) => println!("{line} -> {reply}"),
            Err(problem) => println!("{line} -> sorry, {problem}"),
        }
    }
    println!("{:?}", tracker.by_category());
    println!("{:?}", tracker.expenses[0].note);
}
```
```check
understands add: parse("add 1500 food lunch with Tola") => Ok(Command::Add { amount: 1500, category: "food".to_string(), note: "lunch with Tola".to_string() })
the note is optional: parse("add 700 transport") => Ok(Command::Add { amount: 700, category: "transport".to_string(), note: String::new() })
understands total and undo: (parse("total"), parse("total food"), parse("undo")) => (Ok(Command::Total(None)), Ok(Command::Total(Some("food".to_string()))), Ok(Command::Undo))
explains a missing amount: parse("add") => Err("missing amount".to_string())
explains a bad amount: parse("add lots food") => Err("bad amount: lots".to_string())
explains a missing category: parse("add 500") => Err("missing category".to_string())
explains an unknown command: parse("dance") => Err("unknown command: dance".to_string())
adds and replies: Tracker::new().run("add 1500 food") => Ok("added 1500 to food".to_string())
totals everything: { let mut t = Tracker::new(); t.run("add 100 food").unwrap(); t.run("add 50 fun").unwrap(); t.run("total") } => Ok("150".to_string())
totals one category: { let mut t = Tracker::new(); t.run("add 100 food").unwrap(); t.run("add 50 fun").unwrap(); t.run("total fun") } => Ok("50".to_string())
groups by category: { let mut t = Tracker::new(); t.run("add 100 food").unwrap(); t.run("add 20 food").unwrap(); t.by_category()["food"] } => 120
undoes the last one: { let mut t = Tracker::new(); t.run("add 100 food").unwrap(); (t.run("undo"), t.total(None)) } => (Ok("removed 100 from food".to_string()), 0)
nothing to undo: Tracker::new().run("undo") => Err("nothing to undo".to_string())
```
