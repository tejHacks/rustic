//! Plain functions that WebAssembly can export. JavaScript holds a pointer to
//! the board and reads the cells straight out of WebAssembly memory, so nothing
//! is copied on each frame.
//!
//! Safety, for every function here: `life` must come from `life_new` and must
//! not have been given to `life_free` yet.
#![allow(clippy::missing_safety_doc)]

use crate::Life;

#[unsafe(no_mangle)]
pub extern "C" fn life_new(width: usize, height: usize) -> *mut Life {
    Box::into_raw(Box::new(Life::new(width, height)))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn life_free(life: *mut Life) {
    drop(unsafe { Box::from_raw(life) });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn life_cells(life: *const Life) -> *const u8 {
    unsafe { &*life }.cells().as_ptr()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn life_population(life: *const Life) -> usize {
    unsafe { &*life }.population()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn life_tick(life: *mut Life) {
    unsafe { &mut *life }.tick();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn life_toggle(life: *mut Life, x: usize, y: usize) {
    unsafe { &mut *life }.toggle(x, y);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn life_clear(life: *mut Life) {
    unsafe { &mut *life }.clear();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn life_randomize(life: *mut Life, seed: u32) {
    unsafe { &mut *life }.randomize(seed);
}
