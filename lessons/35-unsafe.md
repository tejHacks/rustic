# Unsafe, carefully
stage: Advanced
learn: Say what `unsafe` allows, and what it doesn't change
learn: Wrap unsafe code in a safe function
learn: Write down why it's correct
react: Like reaching for the DOM with a ref: you step outside what the framework checks, so you keep it small and wrap it up.

Rust's rules are strict, and now and then they refuse something that is actually fine. The compiler can't prove everything. `unsafe` is how you say: "I've checked this part myself."

It doesn't switch the borrow checker off. It only allows five extra things. These are the main three:

- Read or write through a raw pointer, `*const T` or `*mut T`.
- Call a function that is marked `unsafe`.
- Use a `static mut`, a global that can change.

You may never need it in your own programs. But `Vec`, `String` and `Mutex` are built on it, so it's worth seeing what it looks like.

## Raw pointers

Making one is safe. Using one isn't, because nothing guarantees that it points at something real.

```rust
fn main() {
    let mut number = 5;
    let pointer = &raw mut number;

    // SAFETY: `number` is still alive, and nothing else uses it right now.
    unsafe {
        *pointer += 1;
        println!("{}", *pointer);
    }
    println!("{number}");
}
```
```output
6
6
```

Without the `unsafe` block, the compiler refuses:

```rust fails
fn main() {
    let number = 5;
    let pointer = &raw const number;
    println!("{}", *pointer);
}
```
```output
error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
```

The comment that starts with `SAFETY:` is a strong habit in Rust. It explains why this is correct. If you can't write it, the code probably isn't.

## A safe function around it

The goal is always the same: a small unsafe part inside, and a function outside that nobody can misuse. This one gives you two halves of a list that you can change at the same time. The borrow checker won't allow two `&mut` to one list, because it doesn't see that the halves don't overlap.

```rust
fn halves(list: &mut [i32], middle: usize) -> (&mut [i32], &mut [i32]) {
    let length = list.len();
    let start = list.as_mut_ptr();
    assert!(middle <= length); // the promise below depends on this line

    // SAFETY: middle <= length, so both parts lie inside the list,
    // and they don't overlap.
    unsafe {
        (
            std::slice::from_raw_parts_mut(start, middle),
            std::slice::from_raw_parts_mut(start.add(middle), length - middle),
        )
    }
}

fn main() {
    let mut numbers = [1, 2, 3, 4];
    let (left, right) = halves(&mut numbers, 2);
    left[0] = right[1] * 10;
    println!("{numbers:?}");
}
```
```output
[40, 2, 3, 4]
```

The standard library has this one ready for you: `split_at_mut`. Always look there first.

## Unsafe functions

Mark a function `unsafe` when the caller must promise something. Say what, under `# Safety`.

```rust
/// Returns the item at `i` without checking.
///
/// # Safety
/// `i` must be smaller than the length of `items`.
unsafe fn get_fast(items: &[u32], i: usize) -> u32 {
    // SAFETY: the caller promises that `i` is in range.
    unsafe { *items.as_ptr().add(i) }
}

fn main() {
    let items = [10, 20, 30];
    // SAFETY: 1 is smaller than 3.
    println!("{}", unsafe { get_fast(&items, 1) });
}
```
```output
20
```

What if the promise is broken? Then the behaviour is undefined. It may crash, give a wrong number, or seem fine today and fail next month. That's why you keep unsafe code small. A tool called Miri (`cargo miri test`) can find many such mistakes.

## Talking to C

Code in other languages can't make Rust's promises, so calling it is unsafe. This calls a function from C's standard library:

```rust
unsafe extern "C" {
    fn abs(n: i32) -> i32;
}

fn main() {
    // SAFETY: C's abs only reads the number we give it, and -7 has a positive twin.
    println!("{}", unsafe { abs(-7) });
}
```
```output
7
```

> **Common mistakes.** Using `unsafe` to silence the borrow checker. The error is nearly always right. Using it "for speed" without measuring. Safe Rust is usually as fast.

? Does `unsafe` turn off the borrow checker?
= No. References follow the same rules as always. You only get a few extra powers, such as reading through raw pointers.

? Whose job is it to make sure `get_fast` is called correctly?
= The caller's. That's what `unsafe fn` means, and why its documentation has a `# Safety` part.

# Exercise: A safe wrapper

`get_unchecked` reads from a slice without checking the position. Wrap it so nobody can misuse it. `at` takes any position, even a negative one that counts from the end as in Python: `-1` is the last item. Return `None` if it's outside.

hint: First work out the real position: if `i` is negative, it's `items.len() as isize + i`.
hint: Return `None` if the result is below 0 or not smaller than the length. After that check, `unsafe { *items.get_unchecked(real as usize) }` is fine. Write the `SAFETY:` comment.

```start
fn at(items: &[i32], i: isize) -> Option<i32> {
    todo!()
}

fn main() {
    let items = [10, 20, 30];
    println!("{:?} {:?} {:?}", at(&items, 0), at(&items, -1), at(&items, 3));
}
```
```solution
fn at(items: &[i32], i: isize) -> Option<i32> {
    let length = items.len() as isize;
    let real = if i < 0 { length + i } else { i };
    if real < 0 || real >= length {
        return None;
    }
    // SAFETY: we've just checked that 0 <= real < length.
    Some(unsafe { *items.get_unchecked(real as usize) })
}

fn main() {
    let items = [10, 20, 30];
    println!("{:?} {:?} {:?}", at(&items, 0), at(&items, -1), at(&items, 3));
}
```
```check
from the start: at(&[10, 20, 30], 1) => Some(20)
from the end: at(&[10, 20, 30], -1) => Some(30)
the first, from the end: at(&[10, 20, 30], -3) => Some(10)
too far: (at(&[10, 20, 30], 3), at(&[10, 20, 30], -4)) => (None, None)
an empty list: (at(&[], 0), at(&[], -1)) => (None, None)
```

# Exercise: Swap through pointers

`swap` exchanges two values with raw pointers. `swap_items` exchanges two positions in a list, and must be safe for any input: return `false` and change nothing if a position is outside.

hint: In `swap`: read both with `*a` and `*b` into variables, then write them back the other way round.
hint: In `swap_items`: check both positions, then `let start = items.as_mut_ptr();` and `unsafe { swap(start.add(i), start.add(j)) }`.

```start
/// # Safety
/// Both pointers must point at real numbers that nothing else is using.
unsafe fn swap(a: *mut i32, b: *mut i32) {
    todo!()
}

fn swap_items(items: &mut [i32], i: usize, j: usize) -> bool {
    todo!()
}

fn main() {
    let (mut a, mut b) = (1, 2);
    // SAFETY: a and b are alive, and nothing else uses them.
    unsafe { swap(&raw mut a, &raw mut b) };
    let mut items = [7, 8, 9];
    println!("{a} {b} {} {items:?}", swap_items(&mut items, 0, 2));
}
```
```solution
/// # Safety
/// Both pointers must point at real numbers that nothing else is using.
unsafe fn swap(a: *mut i32, b: *mut i32) {
    // SAFETY: the caller promises that both pointers are good.
    unsafe {
        let old_a = *a;
        *a = *b;
        *b = old_a;
    }
}

fn swap_items(items: &mut [i32], i: usize, j: usize) -> bool {
    if i >= items.len() || j >= items.len() {
        return false;
    }
    let start = items.as_mut_ptr();
    // SAFETY: both positions are inside the list, which we have borrowed as &mut.
    unsafe { swap(start.add(i), start.add(j)) };
    true
}

fn main() {
    let (mut a, mut b) = (1, 2);
    // SAFETY: a and b are alive, and nothing else uses them.
    unsafe { swap(&raw mut a, &raw mut b) };
    let mut items = [7, 8, 9];
    println!("{a} {b} {} {items:?}", swap_items(&mut items, 0, 2));
}
```
```check
swaps two numbers: { let (mut a, mut b) = (1, 2); unsafe { swap(&raw mut a, &raw mut b) }; (a, b) } => (2, 1)
swaps in a list: { let mut v = [7, 8, 9]; (swap_items(&mut v, 0, 2), v) } => (true, [9, 8, 7])
the same position: { let mut v = [7, 8]; (swap_items(&mut v, 1, 1), v) } => (true, [7, 8])
outside changes nothing: { let mut v = [7, 8]; (swap_items(&mut v, 0, 2), v) } => (false, [7, 8])
```

# Exercise: Build a Box

`Box` isn't magic. Build your own. `Box::into_raw` and `Box::from_raw` give you a raw pointer to a value on the heap, and turn it back. You need:

- `Deref`, so `*my_box` reaches the value
- `Drop`, so the memory is given back. Without it, every `MyBox` leaks.

hint: `deref` returns a reference: `unsafe { &*self.pointer }`.
hint: `drop`: `drop(unsafe { Box::from_raw(self.pointer) });` makes a real `Box` again, which cleans up after itself.

```start
use std::ops::Deref;

struct MyBox<T> {
    pointer: *mut T, // made by Box::into_raw, and ours alone
}

impl<T> MyBox<T> {
    fn new(value: T) -> Self {
        MyBox { pointer: Box::into_raw(Box::new(value)) }
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        todo!()
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        // give the memory back
    }
}

fn main() {
    let number = MyBox::new(41);
    println!("{}", *number + 1);
    println!("{}", MyBox::new(String::from("hello")).len()); // works for methods too
}
```
```solution
use std::ops::Deref;

struct MyBox<T> {
    pointer: *mut T, // made by Box::into_raw, and ours alone
}

impl<T> MyBox<T> {
    fn new(value: T) -> Self {
        MyBox { pointer: Box::into_raw(Box::new(value)) }
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the pointer came from a Box and is valid until `drop`.
        unsafe { &*self.pointer }
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        // SAFETY: the pointer came from `Box::into_raw`, and `drop` runs only once.
        drop(unsafe { Box::from_raw(self.pointer) });
    }
}

fn main() {
    let number = MyBox::new(41);
    println!("{}", *number + 1);
    println!("{}", MyBox::new(String::from("hello")).len()); // works for methods too
}
```
```check
reaches the value: *MyBox::new(41) + 1 => 42
methods work through it: MyBox::new(String::from("hello")).len() => 5
cleans up its value: { let shared = std::rc::Rc::new(1); drop(MyBox::new(std::rc::Rc::clone(&shared))); std::rc::Rc::strong_count(&shared) } => 1
```
