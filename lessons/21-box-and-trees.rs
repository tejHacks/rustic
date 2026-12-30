//! title: Box and recursive types
//! stage: Advanced
//! react: Your component tree is a recursive type: elements that hold elements. `Box` is how Rust stores a child of unknown depth.
//! try: Remove one `Box<...>` from the enum and read about infinite size.
//! try: Add `Expr::Subtract` and follow the compiler's list.
//!
//! Rust needs to know the size of every type. A type that contains itself would be infinitely
//! large, so you put the inside in a `Box`: a pointer to memory on the heap with one owner.
//!
//! Enums, `match` and `Box` together make Rust lovely for writing languages and parsers.
//! This is a tiny calculator tree.

enum Expr {
    Number(f64),
    Add(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Divide(Box<Expr>, Box<Expr>),
}
use Expr::*;

impl Expr {
    fn eval(&self) -> Result<f64, String> {
        Ok(match self {
            Number(n) => *n,
            Add(a, b) => a.eval()? + b.eval()?,
            Multiply(a, b) => a.eval()? * b.eval()?,
            Divide(a, b) => match b.eval()? {
                0.0 => return Err(format!("can't divide {} by zero", a.show())),
                bottom => a.eval()? / bottom,
            },
        })
    }
    fn show(&self) -> String {
        match self {
            Number(n) => n.to_string(),
            Add(a, b) => format!("({} + {})", a.show(), b.show()),
            Multiply(a, b) => format!("{} * {}", a.show(), b.show()),
            Divide(a, b) => format!("{} / {}", a.show(), b.show()),
        }
    }
}

fn num(n: f64) -> Box<Expr> {
    Box::new(Number(n))
}

fn main() {
    let sum = Multiply(Box::new(Add(num(2.0), num(3.0))), num(4.0));
    println!("{} = {:?}", sum.show(), sum.eval());
    let bad = Divide(num(1.0), Box::new(Add(num(2.0), num(-2.0))));
    println!("{} = {:?}", bad.show(), bad.eval());
}
