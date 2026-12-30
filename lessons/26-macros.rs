//! title: Writing macros
//! stage: Advanced
//! react: JSX is a macro in spirit: nicer syntax that becomes ordinary code before it runs. In Rust you can write your own.
//! try: Call `map! {}` with nothing inside.
//! try: Write a `max!(a, b, c)` macro that calls itself.
//!
//! `macro_rules!` matches patterns of code and writes new code. `$key:expr` captures an
//! expression, and `$( ... ),*` repeats for each one.
//!
//! Reach for a function first. Macros are for what functions can't do: any number of
//! arguments, new syntax, or making several types at once.

use std::collections::BTreeMap;

macro_rules! map {
    ($($key:expr => $value:expr),* $(,)?) => {
        BTreeMap::from([$(($key, $value)),*])
    };
}

/// Makes a wrapper type for each name, so ids can't be mixed up.
macro_rules! ids {
    ($($name:ident),*) => {
        $(
            #[derive(Debug, Clone, Copy, PartialEq)]
            struct $name(u32);
        )*
    };
}

ids!(UserId, OrderId);

fn cancel(order: OrderId, by: UserId) {
    println!("{by:?} cancelled {order:?}");
}

fn main() {
    let stock: BTreeMap<&str, i32> = map! { "rice" => 12, "beans" => 7, };
    println!("{stock:?}");
    cancel(OrderId(88), UserId(1)); // swapping them would not compile
}
