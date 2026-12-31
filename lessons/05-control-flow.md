# Decisions and loops
stage: Basics
learn: Choose what to do with `if` and `else`
learn: Repeat work with `for`, `while` and `loop`
learn: Leave or skip a turn with `break` and `continue`
react: `if` gives back a value, so it does the job of `condition ? a : b` in JSX. `for` does the job of `.map` over a list.

So far your programs run every line once, from top to bottom. Now they'll make decisions and repeat things.

## Decisions with if

```rust
fn main() {
    let temperature = 33;

    if temperature > 35 {
        println!("Very hot");
    } else if temperature > 25 {
        println!("Warm");
    } else {
        println!("Cool");
    }
}
```
```output
Warm
```

Rust tries the conditions from the top and runs the first one that is true. The rest are skipped, so the order matters.

- Compare with `==` (equal), `!=` (not equal), `<`, `>`, `<=` and `>=`.
- Combine with `&&` (and), `||` (or) and `!` (not).

The condition must be a real `true` or `false`. Unlike JavaScript, `if 1` is an error.

## if has a value

An `if` can produce a value, which you can store. Both sides must give the same type.

```rust
fn main() {
    let score = 64;
    let result = if score >= 50 { "pass" } else { "fail" };
    println!("{result}");
}
```
```output
pass
```

## Counting with for

Use `for` when you know what to go through. `1..5` is a range that stops before 5. `1..=5` includes it.

```rust
fn main() {
    for n in 1..5 {
        print!("{n} "); // print! stays on the same line
    }
    println!();

    let mut total = 0;
    for n in 1..=5 {
        total += n;
    }
    println!("1 to 5 add up to {total}");

    for fruit in ["mango", "orange", "pawpaw"] {
        println!("I like {fruit}");
    }
}
```
```output
1 2 3 4 
1 to 5 add up to 15
I like mango
I like orange
I like pawpaw
```

The middle part is a pattern you'll use all the time: make a `mut` variable before the loop, change it on every turn, and use it afterwards.

## while and loop

Use `while` when you repeat until something changes and don't know how many turns that takes. Use `loop` to repeat until you say `break`. A `loop` can hand back a value with its `break`.

```rust
fn main() {
    let mut savings = 1000;
    let mut months = 0;
    while savings < 5000 {
        savings += 1500;
        months += 1;
    }
    println!("{months} months to reach {savings}");

    let mut power = 1;
    let answer = loop {
        power *= 2;
        if power > 1000 {
            break power;
        }
    };
    println!("First power of two over 1000: {answer}");
}
```
```output
3 months to reach 5500
First power of two over 1000: 1024
```

## Skipping a turn

`continue` jumps to the next turn, and `break` ends the loop. A number is even when `n % 2 == 0`: dividing by 2 leaves nothing.

```rust
fn main() {
    for n in 1..=10 {
        if n % 2 == 0 {
            continue; // skip even numbers
        }
        if n > 7 {
            break; // stop completely
        }
        print!("{n} ");
    }
    println!();
}
```
```output
1 3 5 7 
```

> **Common mistakes.** Writing `=` instead of `==` in a condition. Writing `1..10` when you want 10 included. A `while` whose condition never becomes false runs forever. If that happens here, your program is stopped after a few seconds.

? How many times does `for n in 0..3` run, and with which numbers?
= Three times, with 0, 1 and 2. The end of `..` is not included.

? With `score = 90`, what does `if score > 50 { "pass" } else if score > 80 { "distinction" } else { "fail" }` give?
= `pass`. The first true condition wins, so `distinction` can never happen. Check the biggest number first.

# Exercise: Grade a score

Return the grade for a score: 70 and above is `'A'`, 60 and above is `'B'`, 50 and above is `'C'`, and anything lower is `'F'`.

hint: Start from the highest grade, so the first match is the right one.
hint: `if score >= 70 { 'A' } else if score >= 60 { 'B' }` and so on. No semicolons after the letters.

```start
fn grade(score: u32) -> char {
    todo!()
}

fn main() {
    println!("{} {} {}", grade(82), grade(55), grade(20));
}
```
```solution
fn grade(score: u32) -> char {
    if score >= 70 {
        'A'
    } else if score >= 60 {
        'B'
    } else if score >= 50 {
        'C'
    } else {
        'F'
    }
}

fn main() {
    println!("{} {} {}", grade(82), grade(55), grade(20));
}
```
```check
a high score: grade(82) => 'A'
exactly on the line: grade(70) => 'A'
just below the line: grade(69) => 'B'
a middle score: grade(55) => 'C'
a low score: grade(20) => 'F'
```

# Exercise: Add up the even numbers

Add all the even numbers from 1 up to and including `limit`. For a limit of 10 that's 2 + 4 + 6 + 8 + 10, which is 30.

hint: Make `let mut total = 0;` before the loop, and write `total` on the last line of the function.
hint: Loop with `for n in 1..=limit` and add `n` only `if n % 2 == 0`.

```start
fn sum_even(limit: u32) -> u32 {
    todo!()
}

fn main() {
    println!("{}", sum_even(10));
}
```
```solution
fn sum_even(limit: u32) -> u32 {
    let mut total = 0;
    for n in 1..=limit {
        if n % 2 == 0 {
            total += n;
        }
    }
    total
}

fn main() {
    println!("{}", sum_even(10));
}
```
```check
up to 10: sum_even(10) => 30
the limit is included: sum_even(4) => 6
an odd limit: sum_even(5) => 6
nothing to add: sum_even(1) => 0
```

# Exercise: How long until you can afford it?

You save the same amount every month. Return how many months it takes to reach the price. Saving 2000 a month for something that costs 9000 takes 5 months, because after 4 you only have 8000.

If the monthly amount is 0 you'd never get there, so return 0. Solve it with a `while` loop.

hint: You need two `mut` variables: what you've saved, and how many months have passed.
hint: `while saved < price { saved += monthly; months += 1; }`

```start
fn months_to_save(price: u32, monthly: u32) -> u32 {
    todo!()
}

fn main() {
    println!("{} months", months_to_save(9000, 2000));
}
```
```solution
fn months_to_save(price: u32, monthly: u32) -> u32 {
    if monthly == 0 {
        return 0;
    }
    let mut saved = 0;
    let mut months = 0;
    while saved < price {
        saved += monthly;
        months += 1;
    }
    months
}

fn main() {
    println!("{} months", months_to_save(9000, 2000));
}
```
```check
rounds up to a whole month: months_to_save(9000, 2000) => 5
fits exactly: months_to_save(8000, 2000) => 4
already free: months_to_save(0, 2000) => 0
never saves: months_to_save(9000, 0) => 0
```

# Exercise: Is it prime?

A prime number is bigger than 1 and can only be divided evenly by 1 and itself. So 7 is prime, but 9 isn't, because 3 divides it.

Try every number from 2 up to just before `n`. If one divides it with nothing left over, it isn't prime.

hint: Deal with 0 and 1 first: `if n < 2 { return false; }`
hint: Inside the loop, `if n % d == 0 { return false; }`. If the loop ends without finding any, the answer is `true`.

```start
fn is_prime(n: u32) -> bool {
    todo!()
}

fn main() {
    for n in 1..=20 {
        if is_prime(n) {
            print!("{n} ");
        }
    }
    println!();
}
```
```solution
fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    for d in 2..n {
        if n % d == 0 {
            return false;
        }
    }
    true
}

fn main() {
    for n in 1..=20 {
        if is_prime(n) {
            print!("{n} ");
        }
    }
    println!();
}
```
```check
7 is prime: is_prime(7) => true
9 is not: is_prime(9) => false
2 is the smallest prime: is_prime(2) => true
1 is not prime: is_prime(1) => false
a bigger one: is_prime(97) => true
```
