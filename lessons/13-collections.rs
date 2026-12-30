//! title: Lists and maps
//! stage: The heart of Rust
//! react: `Vec` is an array and `HashMap` is a `Map`. `entry` replaces the `counts[x] = (counts[x] ?? 0) + 1` dance.
//! try: Count letters instead of words with `text.chars()`.
//! try: Swap `HashMap` for `BTreeMap` and notice that it keeps its keys sorted.
//!
//! `Vec<T>` is a list that grows. `HashMap<K, V>` looks values up by key. `HashSet<T>` keeps
//! unique values.
//!
//! `list[9]` stops the program if it's out of range. `list.get(9)` gives an `Option` instead.

use std::collections::{HashMap, HashSet};

fn main() {
    let mut queue = vec![3, 1, 2];
    queue.push(9);
    queue.sort();
    queue.retain(|n| n % 2 == 1); // keep the odd ones
    println!("{queue:?} last={:?} missing={:?}", queue.last(), queue.get(9));

    let text = "the cat and the dog and the bird";
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for word in text.split(' ') {
        *counts.entry(word).or_insert(0) += 1;
    }
    let mut ranking: Vec<_> = counts.into_iter().collect();
    ranking.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    for (word, count) in ranking.iter().take(3) {
        println!("{word:<5}{}", "#".repeat(*count as usize));
    }

    let unique: HashSet<char> = "mississippi".chars().collect();
    println!("{} different letters", unique.len());
}
