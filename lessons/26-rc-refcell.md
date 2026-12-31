# Sharing with Rc and RefCell
stage: Bigger programs
learn: Give a value several owners with `Rc`
learn: Change something that is shared, with `RefCell`
learn: Avoid leaks with `Weak`
react: Like a store in context: many components hold it, and one can change it for all of them.

So far each value had one owner. Usually that's enough, but not always. Two friends may share a flat, and it should stay until the last one moves out. When there's no single owner, use `Rc`.

## Rc: several owners

`Rc` stands for reference counted. `Rc::clone` doesn't copy the value. It makes one more handle to the same value and adds 1 to a counter. When a handle goes away, the counter goes down. At 0, the value is cleaned up.

```rust
use std::rc::Rc;

fn main() {
    let flat = Rc::new(String::from("12 Allen Avenue"));
    let ada = Rc::clone(&flat);
    {
        let bayo = Rc::clone(&flat);
        println!("{} people share {bayo}", Rc::strong_count(&flat));
    } // Bayo moves out
    println!("{} now, still at {ada}", Rc::strong_count(&flat));
}
```
```output
3 people share 12 Allen Avenue
2 now, still at 12 Allen Avenue
```

```text
flat ──┐
ada  ──┼──► [ count: 3 | "12 Allen Avenue" ]
bayo ──┘
```

An `Rc` only lets you look, because of the rule from the borrowing lesson: many can read, or one can write.

```rust fails
use std::rc::Rc;

fn main() {
    let list = Rc::new(vec![1, 2]);
    list.push(3);
}
```
```output
error[E0596]: cannot borrow data in an `Rc` as mutable
```

## RefCell: check the rule while running

`RefCell` keeps the borrow rule, but checks it while the program runs instead of when it compiles. You ask with `.borrow()` to look and `.borrow_mut()` to change.

```rust
use std::cell::RefCell;

fn main() {
    let scores = RefCell::new(vec![70, 80]); // note: not mut
    scores.borrow_mut().push(90);
    println!("{:?}", scores.borrow());

    let looking = scores.borrow();
    println!("{}", scores.try_borrow_mut().is_err()); // refused: someone is looking
    println!("{}", looking.len());
}
```
```output
[70, 80, 90]
true
3
```

If you break the rule, `borrow_mut` stops the program with "already borrowed". So keep these borrows short: one line is best.

## Together: shared and changeable

`Rc<RefCell<T>>` is the usual pair. `Rc` shares it, `RefCell` lets you change it.

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Till {
    name: String,
    shop_total: Rc<RefCell<u32>>,
}

impl Till {
    fn sell(&self, price: u32) {
        *self.shop_total.borrow_mut() += price;
        println!("{} sold {price}", self.name);
    }
}

fn main() {
    let total = Rc::new(RefCell::new(0));
    let front = Till { name: "Front".to_string(), shop_total: Rc::clone(&total) };
    let back = Till { name: "Back".to_string(), shop_total: Rc::clone(&total) };
    front.sell(500);
    back.sell(300);
    println!("The shop made {}", total.borrow());
}
```
```output
Front sold 500
Back sold 300
The shop made 800
```

## Weak: know it without keeping it

If a parent has an `Rc` to its child, and the child has one back, neither count can reach 0. They keep each other alive for ever: a memory leak. Make one direction `Weak`. A `Weak` handle doesn't count as an owner. To use it, call `.upgrade()`, which gives `None` if the value has gone.

```rust
use std::rc::{Rc, Weak};

fn main() {
    let manager = Rc::new(String::from("Mrs Obi"));
    let known: Weak<String> = Rc::downgrade(&manager);
    println!("{:?}", known.upgrade());
    drop(manager); // cleans it up now
    println!("{:?}", known.upgrade());
}
```
```output
Some("Mrs Obi")
None
```

> **Common mistakes.** Reaching for `Rc<RefCell<...>>` as soon as the borrow checker complains. Often a clearer owner solves it: let one struct own the list, and pass `&mut` to those who need it. Use sharing when things are truly shared.

? What does `Rc::clone(&big_list)` copy?
= Only the handle, which is one address. The list itself isn't copied. A counter goes up by one.

? You already have `RefCell`. When do you still get the "many readers or one writer" error?
= While the program runs. `borrow_mut` panics if someone is still borrowing.

# Exercise: A shared notice board

Several people write on one board. Each `Person` has a handle to the same list. `post` should add `"name: text"` to it. `invite` makes another person who shares the same board.

hint: `self.board.borrow_mut().push(format!("{}: {text}", self.name));`
hint: In `invite`, share the board with `Rc::clone(&self.board)`. A new `RefCell` would be a different board.

```start
use std::cell::RefCell;
use std::rc::Rc;

struct Person {
    name: String,
    board: Rc<RefCell<Vec<String>>>,
}

impl Person {
    fn new(name: &str) -> Person {
        Person { name: name.to_string(), board: Rc::new(RefCell::new(Vec::new())) }
    }

    fn invite(&self, name: &str) -> Person {
        todo!()
    }

    fn post(&self, text: &str) {
        todo!()
    }
}

fn main() {
    let ada = Person::new("Ada");
    let bayo = ada.invite("Bayo");
    ada.post("hello");
    bayo.post("hi!");
    println!("{:?}", ada.board.borrow());
}
```
```solution
use std::cell::RefCell;
use std::rc::Rc;

struct Person {
    name: String,
    board: Rc<RefCell<Vec<String>>>,
}

impl Person {
    fn new(name: &str) -> Person {
        Person { name: name.to_string(), board: Rc::new(RefCell::new(Vec::new())) }
    }

    fn invite(&self, name: &str) -> Person {
        Person { name: name.to_string(), board: Rc::clone(&self.board) }
    }

    fn post(&self, text: &str) {
        self.board.borrow_mut().push(format!("{}: {text}", self.name));
    }
}

fn main() {
    let ada = Person::new("Ada");
    let bayo = ada.invite("Bayo");
    ada.post("hello");
    bayo.post("hi!");
    println!("{:?}", ada.board.borrow());
}
```
```check
posts with the name: { let a = Person::new("Ada"); a.post("hello"); a.board.borrow().clone() } => vec!["Ada: hello".to_string()]
everyone sees the same board: { let a = Person::new("Ada"); let b = a.invite("Bayo"); b.post("hi"); a.board.borrow().clone() } => vec!["Bayo: hi".to_string()]
the board has two owners: { let a = Person::new("Ada"); let b = a.invite("Bayo"); Rc::strong_count(&b.board) } => 2
strangers have their own: { let a = Person::new("Ada"); let c = Person::new("Chi"); a.post("x"); c.board.borrow().len() } => 0
```

# Exercise: Remember the answers

Some work is slow, so you want to do it once and remember the answer. `Squares` looks unchangeable from outside: `get` takes `&self`. Inside, it keeps its answers in a `RefCell`. Count how many times the slow work is really done, in `worked`.

hint: `worked` is a `Cell`, a simpler `RefCell` for small `Copy` values. Use `self.worked.set(self.worked.get() + 1)`.
hint: First look: `if let Some(answer) = self.known.borrow().get(&n) { return *answer; }`. Then work it out, store it with `borrow_mut().insert(n, answer)`, and return it.

```start
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[derive(Default)]
struct Squares {
    known: RefCell<HashMap<u64, u64>>,
    worked: Cell<u32>,
}

impl Squares {
    fn get(&self, n: u64) -> u64 {
        todo!()
    }
}

fn main() {
    let squares = Squares::default();
    println!("{} {} {}", squares.get(9), squares.get(9), squares.get(4));
    println!("worked {} times, knows {}", squares.worked.get(), squares.known.borrow().len());
}
```
```solution
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[derive(Default)]
struct Squares {
    known: RefCell<HashMap<u64, u64>>,
    worked: Cell<u32>,
}

impl Squares {
    fn get(&self, n: u64) -> u64 {
        if let Some(answer) = self.known.borrow().get(&n) {
            return *answer;
        }
        self.worked.set(self.worked.get() + 1);
        let answer = n * n;
        self.known.borrow_mut().insert(n, answer);
        answer
    }
}

fn main() {
    let squares = Squares::default();
    println!("{} {} {}", squares.get(9), squares.get(9), squares.get(4));
    println!("worked {} times, knows {}", squares.worked.get(), squares.known.borrow().len());
}
```
```check
gives the right answer: Squares::default().get(9) => 81
works only once per number: { let s = Squares::default(); s.get(9); s.get(9); s.get(9); s.worked.get() } => 1
works again for a new number: { let s = Squares::default(); s.get(9); s.get(4); s.worked.get() } => 2
```

# Exercise: Family without leaks

A parent owns its children. A child knows its parent, but doesn't own it. `add_child` must link both ways, with `Weak` for the way back. `parent_name` gives the parent's name, or `None` if there is no parent or it's gone.

hint: Make the child with `Rc::new(Person { ..., parent: RefCell::new(Rc::downgrade(parent)), ... })` and push a clone of it to `parent.children`.
hint: `self.parent.borrow().upgrade().map(|p| p.name.clone())`

```start
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Person {
    name: String,
    parent: RefCell<Weak<Person>>,
    children: RefCell<Vec<Rc<Person>>>,
}

fn person(name: &str) -> Rc<Person> {
    Rc::new(Person { name: name.to_string(), parent: RefCell::new(Weak::new()), children: RefCell::new(Vec::new()) })
}

/// Makes a child, links it to its parent both ways, and returns it.
fn add_child(parent: &Rc<Person>, name: &str) -> Rc<Person> {
    todo!()
}

impl Person {
    fn parent_name(&self) -> Option<String> {
        todo!()
    }
}

fn main() {
    let ngozi = person("Ngozi");
    let emeka = add_child(&ngozi, "Emeka");
    println!("{:?}, {} child", emeka.parent_name(), ngozi.children.borrow().len());
    drop(ngozi);
    println!("{:?}", emeka.parent_name());
}
```
```solution
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Person {
    name: String,
    parent: RefCell<Weak<Person>>,
    children: RefCell<Vec<Rc<Person>>>,
}

fn person(name: &str) -> Rc<Person> {
    Rc::new(Person { name: name.to_string(), parent: RefCell::new(Weak::new()), children: RefCell::new(Vec::new()) })
}

/// Makes a child, links it to its parent both ways, and returns it.
fn add_child(parent: &Rc<Person>, name: &str) -> Rc<Person> {
    let child = person(name);
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(&child));
    child
}

impl Person {
    fn parent_name(&self) -> Option<String> {
        self.parent.borrow().upgrade().map(|p| p.name.clone())
    }
}

fn main() {
    let ngozi = person("Ngozi");
    let emeka = add_child(&ngozi, "Emeka");
    println!("{:?}, {} child", emeka.parent_name(), ngozi.children.borrow().len());
    drop(ngozi);
    println!("{:?}", emeka.parent_name());
}
```
```check
the child knows its parent: { let p = person("Ngozi"); add_child(&p, "Emeka").parent_name() } => Some("Ngozi".to_string())
the parent has the child: { let p = person("Ngozi"); add_child(&p, "Emeka"); let name = p.children.borrow()[0].name.clone(); name } => "Emeka"
no parent: person("Ngozi").parent_name() => None
the child doesn't keep the parent alive: { let p = person("Ngozi"); let c = add_child(&p, "Emeka"); (Rc::strong_count(&p), { drop(p); c.parent_name() }) } => (1, None)
```
