# Project: Shop receipt
stage: Basics
learn: Combine variables, types, functions, decisions and loops in one program
learn: Build something bigger one small function at a time

You've finished the basics, so it's time to build something with them. You'll write the part of a shop's till that works out what a customer pays.

Everything here is from the last five lessons. Nothing new is needed.

## The rules of the shop

- A line on the receipt costs its price times its quantity.
- Orders of 20000 or more get 10% off. Orders of 10000 or more get 5% off. Smaller orders get nothing off.
- VAT of 7.5% is added after the discount.
- Delivery costs 1500, but it's free when the order, before discount and VAT, is 15000 or more.

## A worked example

A customer buys goods for 20000:

```text
subtotal   20000
discount    2000   (10%)
VAT         1350   (7.5% of 18000)
delivery       0   (free from 15000)
total      19350
```

## How to go about it

Write one function, press **Check**, and see its tick appear. Then move to the next. The other checks fail until you get to them, and that's fine. The last function, `total`, uses all the ones before it.

> Working in small steps that you can check is the most useful habit in programming. Even experienced people don't write the whole thing and then hope.

? Why is `discount` its own function, and not a few lines inside `total`?
= You can check it alone, name it, and change the shop's rules in one place without touching the rest.

# Exercise: Build the till

Fill in the five functions. All the amounts are `f64`.

hint: `discount` returns the amount taken off, not the percentage. For 20000 that's 2000.
hint: Check the biggest order first in `discount`, as you did with the grades.
hint: `total` in steps: `let after = subtotal - discount(subtotal);` then return `after + vat(after) + delivery(subtotal)`.
hint: `count_items` is a loop with a running total, over the numbers in the array.

```start
/// The cost of one line on the receipt.
fn line_total(price: f64, quantity: u32) -> f64 {
    todo!()
}

/// How many items were bought, given the quantity on each of the 4 lines.
fn count_items(quantities: [u32; 4]) -> u32 {
    todo!()
}

/// How much money is taken off.
fn discount(subtotal: f64) -> f64 {
    todo!()
}

/// 7.5% of the amount.
fn vat(amount: f64) -> f64 {
    todo!()
}

/// 1500, or free for big orders.
fn delivery(subtotal: f64) -> f64 {
    todo!()
}

/// What the customer pays in the end.
fn total(subtotal: f64) -> f64 {
    todo!()
}

fn main() {
    let rice = line_total(8000.0, 2);
    let oil = line_total(2000.0, 2);
    let subtotal = rice + oil;

    println!("Items     {:>10}", count_items([2, 2, 0, 0]));
    println!("Subtotal  {subtotal:>10.2}"); // :>10 lines numbers up on the right
    println!("Discount  {:>10.2}", discount(subtotal));
    println!("Delivery  {:>10.2}", delivery(subtotal));
    println!("TOTAL     {:>10.2}", total(subtotal));
}
```
```solution
/// The cost of one line on the receipt.
fn line_total(price: f64, quantity: u32) -> f64 {
    price * quantity as f64
}

/// How many items were bought, given the quantity on each of the 4 lines.
fn count_items(quantities: [u32; 4]) -> u32 {
    let mut count = 0;
    for quantity in quantities {
        count += quantity;
    }
    count
}

/// How much money is taken off.
fn discount(subtotal: f64) -> f64 {
    if subtotal >= 20000.0 {
        subtotal * 0.10
    } else if subtotal >= 10000.0 {
        subtotal * 0.05
    } else {
        0.0
    }
}

/// 7.5% of the amount.
fn vat(amount: f64) -> f64 {
    amount * 7.5 / 100.0
}

/// 1500, or free for big orders.
fn delivery(subtotal: f64) -> f64 {
    if subtotal >= 15000.0 { 0.0 } else { 1500.0 }
}

/// What the customer pays in the end.
fn total(subtotal: f64) -> f64 {
    let after = subtotal - discount(subtotal);
    after + vat(after) + delivery(subtotal)
}

fn main() {
    let rice = line_total(8000.0, 2);
    let oil = line_total(2000.0, 2);
    let subtotal = rice + oil;

    println!("Items     {:>10}", count_items([2, 2, 0, 0]));
    println!("Subtotal  {subtotal:>10.2}"); // :>10 lines numbers up on the right
    println!("Discount  {:>10.2}", discount(subtotal));
    println!("Delivery  {:>10.2}", delivery(subtotal));
    println!("TOTAL     {:>10.2}", total(subtotal));
}
```
```check
one line on the receipt: line_total(250.0, 4) => 1000.0
counts the items: count_items([2, 1, 0, 5]) => 8
small orders get no discount: discount(9999.0) => 0.0
medium orders get 5%: discount(10000.0).round() => 500.0
big orders get 10%: discount(20000.0).round() => 2000.0
VAT is 7.5%: vat(1000.0).round() => 75.0
small orders pay for delivery: delivery(14999.0) => 1500.0
big orders get free delivery: delivery(15000.0) => 0.0
the worked example: total(20000.0).round() => 19350.0
a small order: total(1000.0).round() => 2575.0
```
