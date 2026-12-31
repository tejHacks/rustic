# Project: Library desk
stage: Owning data
learn: Design a program around structs that own their data
learn: Decide what each method borrows, changes or takes
learn: Let one type hold a list of another

You'll build the desk of a small library. It owns its books, lends them out, takes them back and answers questions about them.

This uses ownership, borrowing, text and structs from the last four lessons, and loops from before that.

## One new thing: a list that grows

A `Vec` is a list that can grow. You need only this much of it today:

```rust
fn main() {
    let mut names: Vec<String> = Vec::new(); // an empty list
    names.push(String::from("Sade")); // the list owns it now
    names.push(String::from("Musa"));

    for name in &names {
        println!("{name}"); // looking
    }
    for name in &mut names {
        name.push('!'); // changing
    }
    println!("{names:?}, {} of them", names.len());
}
```
```output
Sade
Musa
["Sade!", "Musa!"], 2 of them
```

The `&` matters. `for name in &names` borrows each item. Without it, the loop would take the items out, and the list would be gone afterwards.

## The design

```text
Library  owns  Vec<Book>
Book     owns  title: String, borrower: String

An empty borrower means the book is on the shelf.
```

- `add` needs to change the library: `&mut self`.
- `lend` and `give_back` change a book inside it: `&mut self`.
- `available` only counts: `&self`.

> Titles should match whatever the capitals. `a.eq_ignore_ascii_case(b)` compares two texts that way.

? Why does `Book` hold a `String` and not a `&str`?
= The library keeps its books for a long time, so it should own the text. A `&str` would depend on text that lives somewhere else.

# Exercise: Run the desk

Fill in the methods. `lend` returns `true` if the book was found on the shelf and lent out. It returns `false` if there's no such book, or someone already has it.

hint: `add` is `self.books.push(Book { title: title.to_string(), borrower: String::new() });`
hint: In `lend`, loop with `for book in &mut self.books` so you can change the one you find, and `return true` as soon as you've changed it.
hint: A book is on the shelf when `book.borrower.is_empty()`.
hint: `borrowed_by` counts the books whose `borrower == person`.

```start
#[derive(Debug)]
struct Book {
    title: String,
    borrower: String,
}

struct Library {
    books: Vec<Book>,
}

impl Library {
    fn new() -> Library {
        todo!()
    }

    /// Puts a new book on the shelf.
    fn add(&mut self, title: &str) {
        todo!()
    }

    /// Lends a book that's on the shelf.
    fn lend(&mut self, title: &str, person: &str) -> bool {
        todo!()
    }

    /// Takes back a book that's out.
    fn give_back(&mut self, title: &str) -> bool {
        todo!()
    }

    /// How many books are on the shelf.
    fn available(&self) -> usize {
        todo!()
    }

    /// How many books one person has.
    fn borrowed_by(&self, person: &str) -> usize {
        todo!()
    }
}

fn main() {
    let mut library = Library::new();
    library.add("Things Fall Apart");
    library.add("Half of a Yellow Sun");

    println!("{}", library.lend("things fall apart", "Uche"));
    println!("{}", library.lend("Things Fall Apart", "Tola")); // already out
    println!("on the shelf: {}", library.available());
    println!("Uche has {}", library.borrowed_by("Uche"));
    println!("{}", library.give_back("Things Fall Apart"));
    println!("on the shelf: {}", library.available());
}
```
```solution
#[derive(Debug)]
struct Book {
    title: String,
    borrower: String,
}

struct Library {
    books: Vec<Book>,
}

impl Library {
    fn new() -> Library {
        Library { books: Vec::new() }
    }

    /// Puts a new book on the shelf.
    fn add(&mut self, title: &str) {
        self.books.push(Book { title: title.to_string(), borrower: String::new() });
    }

    /// Lends a book that's on the shelf.
    fn lend(&mut self, title: &str, person: &str) -> bool {
        for book in &mut self.books {
            if book.title.eq_ignore_ascii_case(title) && book.borrower.is_empty() {
                book.borrower = person.to_string();
                return true;
            }
        }
        false
    }

    /// Takes back a book that's out.
    fn give_back(&mut self, title: &str) -> bool {
        for book in &mut self.books {
            if book.title.eq_ignore_ascii_case(title) && !book.borrower.is_empty() {
                book.borrower.clear();
                return true;
            }
        }
        false
    }

    /// How many books are on the shelf.
    fn available(&self) -> usize {
        let mut count = 0;
        for book in &self.books {
            if book.borrower.is_empty() {
                count += 1;
            }
        }
        count
    }

    /// How many books one person has.
    fn borrowed_by(&self, person: &str) -> usize {
        let mut count = 0;
        for book in &self.books {
            if book.borrower == person {
                count += 1;
            }
        }
        count
    }
}

fn main() {
    let mut library = Library::new();
    library.add("Things Fall Apart");
    library.add("Half of a Yellow Sun");

    println!("{}", library.lend("things fall apart", "Uche"));
    println!("{}", library.lend("Things Fall Apart", "Tola")); // already out
    println!("on the shelf: {}", library.available());
    println!("Uche has {}", library.borrowed_by("Uche"));
    println!("{}", library.give_back("Things Fall Apart"));
    println!("on the shelf: {}", library.available());
}
```
```check
a new library is empty: Library::new().available() => 0
books go on the shelf: { let mut l = Library::new(); l.add("A"); l.add("B"); l.available() } => 2
lends a book: { let mut l = Library::new(); l.add("A"); (l.lend("A", "Uche"), l.available()) } => (true, 0)
capitals don't matter: { let mut l = Library::new(); l.add("Purple Hibiscus"); l.lend("purple hibiscus", "Uche") } => true
won't lend a book twice: { let mut l = Library::new(); l.add("A"); l.lend("A", "Uche"); (l.lend("A", "Tola"), l.borrowed_by("Uche")) } => (false, 1)
can't lend what it doesn't have: { let mut l = Library::new(); l.lend("A", "Uche") } => false
takes a book back: { let mut l = Library::new(); l.add("A"); l.lend("A", "Uche"); (l.give_back("a"), l.available()) } => (true, 1)
can't take back what's on the shelf: { let mut l = Library::new(); l.add("A"); l.give_back("A") } => false
a second copy can go out: { let mut l = Library::new(); l.add("A"); l.add("A"); l.lend("A", "Uche"); l.lend("A", "Uche"); l.borrowed_by("Uche") } => 2
```
