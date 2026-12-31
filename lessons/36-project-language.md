# Project: Your own language
stage: Advanced
learn: Turn text into tokens, tokens into a tree, and a tree into results
learn: Bring together enums, `Box`, `Result`, lifetimes, iterators and maps
learn: Finish the course with something real

The last project. You'll write an interpreter: a program that runs programs. It understands this:

```text
price = 1500
people = 4
total = price * people + 500
print total
print (total - 500) / people
```

Every programming language starts this way, Rust included. It sounds like a lot, but you've already done each part: reading words, matching enums, walking a tree and looking things up in a map.

## Three steps

```text
"2 + 3 * 4"
     │ tokens      cut the text into pieces
     ▼
[Num(2), Op('+'), Num(3), Op('*'), Num(4)]
     │ Parser      decide what belongs together
     ▼
     +
    / \
   2   *           3 * 4 sits deeper, so it's done first
      / \
     3   4
     │ evaluate    walk the tree
     ▼
    14
```

## How the parser gets the order right

Multiplying comes before adding. The trick is one function per level, where each asks the next level for its parts:

```text
sum      = product, then any number of:  + product  or  - product
product  = atom,    then any number of:  * atom     or  / atom
atom     = a number, a name, or ( sum )
```

When `sum` asks for a part, `product` takes everything that belongs to the multiplication before it answers. So `3 * 4` is grouped before `sum` sees it. Brackets start again from the top.

You'll need to look at the next token without taking it. That's what `Peekable` is for:

```rust
fn main() {
    let mut letters = "aab".chars().peekable();
    println!("{:?}", letters.peek()); // look
    println!("{:?}", letters.next()); // take
    println!("{:?}", letters.next_if(|c| *c == 'a')); // take only if it fits
    println!("{:?}", letters.next_if(|c| *c == 'a'));
    println!("{:?}", letters.next());
}
```
```output
Some('a')
Some('a')
Some('a')
None
Some('b')
```

## The errors

- `"unexpected character: ?"` from `tokens`
- `"unexpected end"` when something is missing
- `"unexpected token"` when something is in the wrong place
- `"unknown name: x"` and `"division by zero"` from `evaluate`
- In a program, `run` puts the line number in front: `"line 3: unknown name: x"`

? Why build a tree, and not work the answer out while reading?
= The tree separates understanding from doing. With it you can also print the program, check it, or run it many times. Real compilers do the same.

# Exercise: Build the interpreter

Work from top to bottom, and check after each function. When all the ticks are there, you've written a programming language.

hint: `tokens`: loop with `while let Some(&c) = chars.peek()`. For a number, keep taking with `while let Some(d) = chars.next_if(|d| d.is_ascii_digit() || *d == '.')`. Names work the same way with `is_alphanumeric`.
hint: `sum`: `let mut left = self.product()?;` then `while let Some(Token::Op(op)) = self.tokens.next_if(|t| matches!(t, Token::Op('+' | '-')))` and inside, `left = Expr::Binary(Box::new(left), op, Box::new(self.product()?));`
hint: `atom`: `match self.tokens.next() { Some(Token::Num(n)) => ..., Some(Token::Name(n)) => ..., Some(Token::Op('(')) => { let inside = self.sum()?; then the next token must be ')' }, Some(_) => Err("unexpected token"...), None => Err("unexpected end"...) }`
hint: `run`: for each line that isn't empty, use `strip_prefix("print ")` for printing, and `split_once('=')` for `name = value`. Anything else is an "unexpected token".

```start
use std::collections::HashMap;
use std::iter::Peekable;
use std::vec::IntoIter;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Name(String),
    Op(char), // + - * / ( )
}

#[derive(Debug, PartialEq)]
enum Expr {
    Num(f64),
    Name(String),
    Binary(Box<Expr>, char, Box<Expr>),
}

type Vars = HashMap<String, f64>;

/// Step 1: cuts text into tokens. Spaces are skipped.
fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let mut chars = text.chars().peekable();
    let mut list: Vec<Token> = Vec::new();
    todo!()
}

struct Parser {
    tokens: Peekable<IntoIter<Token>>,
}

/// Step 2: turns tokens into a tree.
impl Parser {
    fn sum(&mut self) -> Result<Expr, String> {
        todo!()
    }

    fn product(&mut self) -> Result<Expr, String> {
        todo!()
    }

    fn atom(&mut self) -> Result<Expr, String> {
        todo!()
    }
}

/// Text to tree. Nothing may be left over at the end.
fn parse(text: &str) -> Result<Expr, String> {
    let mut parser = Parser { tokens: tokens(text)?.into_iter().peekable() };
    let expr = parser.sum()?;
    match parser.tokens.next() {
        Some(_) => Err("unexpected token".to_string()),
        None => Ok(expr),
    }
}

/// Step 3: walks the tree.
fn evaluate(expr: &Expr, vars: &Vars) -> Result<f64, String> {
    todo!()
}

/// Runs a whole program and returns what it printed.
fn run(program: &str) -> Result<Vec<String>, String> {
    todo!()
}

fn main() {
    let program = "
price = 1500
people = 4
total = price * people + 500
print total
print (total - 500) / people";

    match run(program) {
        Ok(lines) => lines.iter().for_each(|line| println!("{line}")),
        Err(problem) => println!("{problem}"),
    }
    println!("{:?}", run("print 1\nprint x"));
}
```
```solution
use std::collections::HashMap;
use std::iter::Peekable;
use std::vec::IntoIter;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Name(String),
    Op(char), // + - * / ( )
}

#[derive(Debug, PartialEq)]
enum Expr {
    Num(f64),
    Name(String),
    Binary(Box<Expr>, char, Box<Expr>),
}

type Vars = HashMap<String, f64>;

/// Step 1: cuts text into tokens. Spaces are skipped.
fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let mut chars = text.chars().peekable();
    let mut list: Vec<Token> = Vec::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            let mut number = String::new();
            while let Some(d) = chars.next_if(|d| d.is_ascii_digit() || *d == '.') {
                number.push(d);
            }
            list.push(Token::Num(number.parse().map_err(|_| format!("bad number: {number}"))?));
        } else if c.is_alphabetic() {
            let mut name = String::new();
            while let Some(l) = chars.next_if(|l| l.is_alphanumeric() || *l == '_') {
                name.push(l);
            }
            list.push(Token::Name(name));
        } else {
            chars.next();
            match c {
                '+' | '-' | '*' | '/' | '(' | ')' => list.push(Token::Op(c)),
                c if c.is_whitespace() => {}
                _ => return Err(format!("unexpected character: {c}")),
            }
        }
    }
    Ok(list)
}

struct Parser {
    tokens: Peekable<IntoIter<Token>>,
}

/// Step 2: turns tokens into a tree.
impl Parser {
    fn sum(&mut self) -> Result<Expr, String> {
        let mut left = self.product()?;
        while let Some(Token::Op(op)) = self.tokens.next_if(|t| matches!(t, Token::Op('+' | '-'))) {
            left = Expr::Binary(Box::new(left), op, Box::new(self.product()?));
        }
        Ok(left)
    }

    fn product(&mut self) -> Result<Expr, String> {
        let mut left = self.atom()?;
        while let Some(Token::Op(op)) = self.tokens.next_if(|t| matches!(t, Token::Op('*' | '/'))) {
            left = Expr::Binary(Box::new(left), op, Box::new(self.atom()?));
        }
        Ok(left)
    }

    fn atom(&mut self) -> Result<Expr, String> {
        match self.tokens.next() {
            Some(Token::Num(n)) => Ok(Expr::Num(n)),
            Some(Token::Name(name)) => Ok(Expr::Name(name)),
            Some(Token::Op('(')) => {
                let inside = self.sum()?;
                match self.tokens.next() {
                    Some(Token::Op(')')) => Ok(inside),
                    Some(_) => Err("unexpected token".to_string()),
                    None => Err("unexpected end".to_string()),
                }
            }
            Some(_) => Err("unexpected token".to_string()),
            None => Err("unexpected end".to_string()),
        }
    }
}

/// Text to tree. Nothing may be left over at the end.
fn parse(text: &str) -> Result<Expr, String> {
    let mut parser = Parser { tokens: tokens(text)?.into_iter().peekable() };
    let expr = parser.sum()?;
    match parser.tokens.next() {
        Some(_) => Err("unexpected token".to_string()),
        None => Ok(expr),
    }
}

/// Step 3: walks the tree.
fn evaluate(expr: &Expr, vars: &Vars) -> Result<f64, String> {
    match expr {
        Expr::Num(n) => Ok(*n),
        Expr::Name(name) => vars.get(name).copied().ok_or(format!("unknown name: {name}")),
        Expr::Binary(left, op, right) => {
            let (left, right) = (evaluate(left, vars)?, evaluate(right, vars)?);
            match op {
                '+' => Ok(left + right),
                '-' => Ok(left - right),
                '*' => Ok(left * right),
                _ if right == 0.0 => Err("division by zero".to_string()),
                _ => Ok(left / right),
            }
        }
    }
}

/// Runs a whole program and returns what it printed.
fn run(program: &str) -> Result<Vec<String>, String> {
    let mut vars = Vars::new();
    let mut printed = Vec::new();
    for (i, line) in program.lines().enumerate() {
        let line = line.trim();
        let at = |problem: String| format!("line {}: {problem}", i + 1);
        if line.is_empty() {
            continue;
        }
        if let Some(text) = line.strip_prefix("print ") {
            let value = parse(text).and_then(|e| evaluate(&e, &vars)).map_err(at)?;
            printed.push(value.to_string());
        } else {
            let (name, text) = line.split_once('=').ok_or_else(|| at("unexpected token".to_string()))?;
            let value = parse(text).and_then(|e| evaluate(&e, &vars)).map_err(at)?;
            vars.insert(name.trim().to_string(), value);
        }
    }
    Ok(printed)
}

fn main() {
    let program = "
price = 1500
people = 4
total = price * people + 500
print total
print (total - 500) / people";

    match run(program) {
        Ok(lines) => lines.iter().for_each(|line| println!("{line}")),
        Err(problem) => println!("{problem}"),
    }
    println!("{:?}", run("print 1\nprint x"));
}
```
```check
cuts text into tokens: tokens("2 + x1") => Ok(vec![Token::Num(2.0), Token::Op('+'), Token::Name("x1".to_string())])
spaces don't matter: tokens("10*(2.5)").map(|t| t.len()) => Ok(5)
refuses strange characters: tokens("2 ? 3") => Err("unexpected character: ?".to_string())
reads a single number: parse("7") => Ok(Expr::Num(7.0))
builds a tree: parse("1 + a") => Ok(Expr::Binary(Box::new(Expr::Num(1.0)), '+', Box::new(Expr::Name("a".to_string()))))
multiplies before adding: evaluate(&parse("2 + 3 * 4").unwrap(), &Vars::new()) => Ok(14.0)
goes from left to right: evaluate(&parse("10 - 3 - 2").unwrap(), &Vars::new()) => Ok(5.0)
brackets come first: evaluate(&parse("(2 + 3) * 4").unwrap(), &Vars::new()) => Ok(20.0)
notices something missing: (parse("2 +"), parse("(2")) => (Err("unexpected end".to_string()), Err("unexpected end".to_string()))
notices something extra: parse("2 3") => Err("unexpected token".to_string())
won't divide by zero: evaluate(&parse("1 / 0").unwrap(), &Vars::new()) => Err("division by zero".to_string())
runs a program: run("a = 6\nb = a / 4\n\nprint a * b\nprint b") => Ok(vec!["9".to_string(), "1.5".to_string()])
says which line is wrong: run("a = 1\n\nprint a + x") => Err("line 3: unknown name: x".to_string())
```
