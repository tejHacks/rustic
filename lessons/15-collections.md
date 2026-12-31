# Lists, maps and sets
stage: Choices and errors
learn: Keep items in order with `Vec`
learn: Look things up by name with `HashMap`
learn: Remove duplicates with `HashSet`
react: `Vec` is an array, `HashMap` is a `Map` and `HashSet` is a `Set`. The difference is that all items have the same type, and the collection owns them.

Most programs hold many of something. These three collections cover nearly every case.

- `Vec`: items in order. Use it by default.
- `HashMap`: finds a value by its key, like a phone book. Fast even with a million entries.
- `HashSet`: remembers which items it has seen. No duplicates.

## Vec: a list that grows

```rust
fn main() {
    let mut queue = vec!["Ada", "Bayo", "Chi"];
    queue.push("Dele"); // at the end
    println!("{:?}", queue.pop()); // takes the last one off
    queue.insert(1, "Efe"); // at position 1
    let gone = queue.remove(0); // from position 0
    println!("{gone} left, now {queue:?}");

    let mut prices = vec![300, 100, 200];
    prices.sort();
    println!("{prices:?}, first {}, has 200: {}", prices[0], prices.contains(&200));
}
```
```output
Some("Dele")
Ada left, now ["Efe", "Bayo", "Chi"]
[100, 200, 300], first 100, has 200: true
```

`prices[9]` stops the program when there's no such position. `prices.get(9)` gives an `Option` instead.

## Going through a Vec

You choose with `&` whether the loop looks, changes or takes. This is the ownership lesson again.

```rust
fn main() {
    let mut prices = vec![100, 200];
    for price in &mut prices {
        *price += 10; // change each one
    }
    for (i, price) in prices.iter().enumerate() {
        println!("{}. {price}", i + 1); // look, with a position
    }
}
```
```output
1. 110
2. 210
```

## HashMap: look up by key

You must bring it in with `use`, since it isn't loaded for you.

```rust
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert("rice".to_string(), 40);
    stock.insert("beans".to_string(), 15);
    stock.insert("rice".to_string(), 35); // same key: replaces the value

    println!("{:?}", stock.get("rice"));
    println!("{:?}", stock.get("yam")); // not there
    println!("{}", stock.contains_key("beans"));

    if let Some(amount) = stock.get_mut("beans") {
        *amount -= 5;
    }
    println!("{}", stock["beans"]); // stops the program if it's missing
}
```
```output
Some(35)
None
true
10
```

A `HashMap` has no order. If you print one, the entries can come out differently each time. When order matters, collect the keys and sort them, or use `BTreeMap`, which works the same but keeps its keys sorted.

## Counting things: entry

"Add one, or start at one" comes up constantly. `entry(key).or_insert(0)` finds the value, or puts 0 there first. Either way you get a `&mut` to it.

```rust
use std::collections::BTreeMap;

fn main() {
    let votes = ["yes", "no", "yes", "yes"];
    let mut counts = BTreeMap::new();
    for vote in votes {
        *counts.entry(vote).or_insert(0) += 1;
    }
    for (vote, count) in &counts {
        println!("{vote}: {count}");
    }
}
```
```output
no: 1
yes: 3
```

## HashSet: have I seen this?

```rust
use std::collections::HashSet;

fn main() {
    let mut seen = HashSet::new();
    for ticket in [7, 3, 7, 9] {
        if !seen.insert(ticket) {
            // insert gives false if it was already there
            println!("ticket {ticket} was used twice");
        }
    }
    println!("{} different tickets", seen.len());
}
```
```output
ticket 7 was used twice
3 different tickets
```

> **Common mistakes.** Changing a list while looping over it, which the borrow rule stops. Expecting a `HashMap` to keep its order. Writing `map.get(name)` with a `String`: it needs a reference, `map.get(&name)`.

? You need the price of a product, given its name, thousands of times. Vec or HashMap?
= `HashMap`. A `Vec` would have to look through the products one by one each time.

? What does `*counts.entry("a").or_insert(0) += 1` do the first time it sees "a"?
= It puts 0 there, then adds 1, so the count is 1.

# Exercise: Remove duplicates

Return the numbers without repeats, keeping the order in which they first appeared. `[3, 1, 3, 2, 1]` becomes `[3, 1, 2]`.

hint: Use a `HashSet` to remember what you've seen, and a new `Vec` for the answer.
hint: `if seen.insert(n) { result.push(n); }`

```start
use std::collections::HashSet;

fn unique(numbers: &[i32]) -> Vec<i32> {
    let mut seen: HashSet<i32> = HashSet::new();
    todo!()
}

fn main() {
    println!("{:?}", unique(&[3, 1, 3, 2, 1]));
}
```
```solution
use std::collections::HashSet;

fn unique(numbers: &[i32]) -> Vec<i32> {
    let mut seen: HashSet<i32> = HashSet::new();
    let mut result = Vec::new();
    for &n in numbers {
        if seen.insert(n) {
            result.push(n);
        }
    }
    result
}

fn main() {
    println!("{:?}", unique(&[3, 1, 3, 2, 1]));
}
```
```check
keeps the first of each: unique(&[3, 1, 3, 2, 1]) => vec![3, 1, 2]
nothing repeated: unique(&[1, 2]) => vec![1, 2]
all the same: unique(&[5, 5, 5]) => vec![5]
an empty list: unique(&[]) => Vec::<i32>::new()
```

# Exercise: Count the words

Count how often each word appears. Capital letters don't matter, so `The` and `the` are the same word.

hint: `for word in text.to_lowercase().split_whitespace()`
hint: The keys are owned, so use `word.to_string()` with `entry`.

```start
use std::collections::HashMap;

fn word_count(text: &str) -> HashMap<String, u32> {
    todo!()
}

fn main() {
    let counts = word_count("The cat saw the other cat");
    println!("the: {:?}, cat: {:?}", counts.get("the"), counts.get("cat"));
}
```
```solution
use std::collections::HashMap;

fn word_count(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.to_lowercase().split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = word_count("The cat saw the other cat");
    println!("the: {:?}, cat: {:?}", counts.get("the"), counts.get("cat"));
}
```
```check
counts a repeated word: word_count("a cat and a dog")["a"] => 2
capitals don't matter: word_count("The cat saw the other cat")["the"] => 2
knows how many different words: word_count("one two two three three three").len() => 3
an empty text: word_count("").len() => 0
```

# Exercise: Stock room

`sell` takes items out of the stock. Return the errors exactly as written:

- `"no yam in stock"` if the product isn't there, with its name
- `"only 3 rice left"` if there aren't enough, with the number and name

If it works, reduce the stock and return how many are left.

hint: `let amount = stock.get_mut(product).ok_or(format!("no {product} in stock"))?;` turns a missing product into an error. `ok_or` changes an `Option` into a `Result`.
hint: `amount` is a `&mut u32`, so compare and change `*amount`.

```start
use std::collections::HashMap;

fn sell(stock: &mut HashMap<String, u32>, product: &str, quantity: u32) -> Result<u32, String> {
    todo!()
}

fn shop() -> HashMap<String, u32> {
    HashMap::from([("rice".to_string(), 10), ("beans".to_string(), 3)])
}

fn main() {
    let mut stock = shop();
    println!("{:?}", sell(&mut stock, "rice", 7));
    println!("{:?}", sell(&mut stock, "rice", 7));
    println!("{:?}", sell(&mut stock, "yam", 1));
}
```
```solution
use std::collections::HashMap;

fn sell(stock: &mut HashMap<String, u32>, product: &str, quantity: u32) -> Result<u32, String> {
    let amount = stock.get_mut(product).ok_or(format!("no {product} in stock"))?;
    if quantity > *amount {
        return Err(format!("only {amount} {product} left"));
    }
    *amount -= quantity;
    Ok(*amount)
}

fn shop() -> HashMap<String, u32> {
    HashMap::from([("rice".to_string(), 10), ("beans".to_string(), 3)])
}

fn main() {
    let mut stock = shop();
    println!("{:?}", sell(&mut stock, "rice", 7));
    println!("{:?}", sell(&mut stock, "rice", 7));
    println!("{:?}", sell(&mut stock, "yam", 1));
}
```
```check
sells and says what's left: sell(&mut shop(), "rice", 7) => Ok(3)
the stock really changes: { let mut s = shop(); sell(&mut s, "rice", 4).unwrap(); s["rice"] } => 6
can sell the last one: sell(&mut shop(), "beans", 3) => Ok(0)
not enough: sell(&mut shop(), "beans", 5) => Err("only 3 beans left".to_string())
not in the shop: sell(&mut shop(), "yam", 1) => Err("no yam in stock".to_string())
```
