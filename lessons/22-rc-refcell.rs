//! title: Sharing with Rc and RefCell
//! stage: Advanced
//! react: `Rc<RefCell<T>>` behaves like a shared `useRef` or a small store: many parts hold it, and any of them can change it.
//! try: Hold `let a = store.borrow_mut();` and then call `store.borrow()`. It compiles, but what happens when it runs?
//! try: Print `Rc::strong_count` again after `drop(cart)`.
//!
//! Sometimes one owner isn't enough. `Rc` counts how many owners there are and cleans up when
//! the last one leaves.
//!
//! `RefCell` moves the borrowing rules from compile time to run time: many readers or one
//! writer, or it panics. Use it when you know better than the compiler, and keep each borrow
//! short. `Weak` points back without owning, so loops still get cleaned up.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Default)]
struct Store {
    count: i32,
    listeners: Vec<Box<dyn Fn(i32)>>,
}

fn dispatch(store: &Rc<RefCell<Store>>, change: i32) {
    store.borrow_mut().count += change; // the borrow ends on this line
    let store = store.borrow();
    store.listeners.iter().for_each(|tell| tell(store.count));
}

struct Child {
    parent: RefCell<Weak<String>>,
}

fn main() {
    let store = Rc::new(RefCell::new(Store::default()));
    store.borrow_mut().listeners.push(Box::new(|n| println!("header shows {n}")));

    let cart = Rc::clone(&store); // another owner of the same store
    dispatch(&cart, 2);
    dispatch(&store, 3);
    println!("owners: {}", Rc::strong_count(&store));
    drop(cart);

    let parent = Rc::new(String::from("App"));
    let child = Child { parent: RefCell::new(Rc::downgrade(&parent)) };
    println!("{:?}", child.parent.borrow().upgrade());
    drop(parent);
    println!("{:?}", child.parent.borrow().upgrade()); // gone, and safely so
}
