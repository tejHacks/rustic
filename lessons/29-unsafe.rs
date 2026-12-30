//! title: Unsafe, carefully
//! stage: Advanced
//! react: Like `dangerouslySetInnerHTML`: the name is a warning. You take over a check that is normally done for you.
//! try: Call `swap_ends` with a list of one item. The safe wrapper still protects you.
//! try: Take away the `unsafe` block and read what the compiler lists.
//!
//! A few things can't be checked by the compiler, such as following a raw pointer or calling
//! C code. `unsafe` lets you do them and says "I checked this myself".
//!
//! It doesn't turn off the borrow checker. The habit to learn is to keep `unsafe` tiny, write
//! down why it's sound, and wrap it in a safe function. The Life project does exactly this to
//! share memory with JavaScript.

/// Swaps the first and last items without bounds checks.
fn swap_ends<T>(items: &mut [T]) {
    if items.len() < 2 {
        return;
    }
    let first = items.as_mut_ptr();
    // SAFETY: there are at least two items, so both pointers are inside the
    // slice and different, and `&mut` proves nobody else is using it.
    unsafe {
        let last = first.add(items.len() - 1);
        std::ptr::swap(first, last);
    }
}

unsafe extern "C" {
    // A real function from the C standard library.
    safe fn abs(n: i32) -> i32;
}

fn main() {
    let mut words = ["world", "big", "hello"];
    swap_ends(&mut words);
    println!("{}", words.join(" "));

    swap_ends::<i32>(&mut []);
    println!("empty is fine");
    println!("C says {}", abs(-42));
}
