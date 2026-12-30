//! title: Enums and match
//! stage: The heart of Rust
//! react: This is a discriminated union with a reducer. `match` is a `switch` that refuses to compile if you forget a case.
//! try: Add `Action::Double` to the enum only. The compiler shows every place that needs it.
//! try: Add a guard: `Action::Add(n) if *n > 100 => 100,` above the normal `Add` line.
//!
//! An enum is a value that is one of several kinds, and each kind can carry its own data.
//!
//! `match` looks at which kind you have and unpacks it. It must cover every kind, so adding
//! one later turns into a to-do list written by the compiler. This makes impossible states
//! impossible to write.

#[derive(Debug)]
enum Action {
    Add(i32),
    Set { value: i32, reason: String },
    Reset,
}

fn reduce(state: i32, action: &Action) -> i32 {
    match action {
        Action::Add(n) => state + n,
        Action::Set { value, reason } => {
            println!("  set because {reason}");
            *value
        }
        Action::Reset => 0,
    }
}

fn main() {
    let actions = [
        Action::Add(5),
        Action::Set { value: 40, reason: "a bonus".into() },
        Action::Add(2),
        Action::Reset,
    ];
    let mut state = 0;
    for action in &actions {
        state = reduce(state, action);
        println!("{action:?} -> {state}");
    }
}
