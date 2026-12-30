//! title: Handling errors
//! stage: The heart of Rust
//! react: Instead of `try/catch` around a fetch, the possible failure is part of the return type. `?` passes it up like an error boundary.
//! try: Change "8080" to "99999" and to "" and compare.
//! try: Add a `TooLow` error for ports under 1024.
//!
//! A function that can fail returns `Result<T, E>`: either `Ok(value)` or `Err(problem)`.
//! There are no hidden exceptions.
//!
//! `?` means "give me the value, or return this error to my caller". It also converts the
//! error using `From`, so different failures fit into your one error type.

use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Missing,
    NotANumber(ParseIntError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Missing => write!(f, "no port was given"),
            ConfigError::NotANumber(e) => write!(f, "the port is wrong: {e}"),
        }
    }
}
impl std::error::Error for ConfigError {}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::NotANumber(e)
    }
}

fn read_port(text: &str) -> Result<u16, ConfigError> {
    if text.is_empty() {
        return Err(ConfigError::Missing);
    }
    let port = text.trim().parse()?; // converts the error for us
    Ok(port)
}

fn main() {
    for text in ["8080", "", "80a", "70000"] {
        match read_port(text) {
            Ok(port) => println!("{text:?} -> port {port}"),
            Err(problem) => println!("{text:?} -> {problem}"),
        }
    }
}
