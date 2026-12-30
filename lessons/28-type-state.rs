//! title: Making mistakes impossible
//! stage: Advanced
//! react: Like a form wizard where Submit doesn't exist until the form is valid. Here the compiler removes the button.
//! try: Call `.send()` straight after `Request::new(...)`.
//! try: Add a `retries(self, n: u8)` method that works in every state.
//!
//! Types can describe a process, not just data. `Request<NoUrl>` and `Request<Ready>` are
//! different types, and only `Ready` has a `send` method. Using it wrongly doesn't fail when
//! it runs. It never compiles.
//!
//! Const generics do the same with numbers: `Matrix<2, 3>` carries its size in its type, so
//! only shapes that fit can be multiplied.

use std::marker::PhantomData;

struct NoUrl;
struct Ready;

struct Request<State> {
    method: &'static str,
    url: String,
    state: PhantomData<State>, // takes no memory at all
}

impl Request<NoUrl> {
    fn new(method: &'static str) -> Self {
        Request { method, url: String::new(), state: PhantomData }
    }
    fn url(self, url: &str) -> Request<Ready> {
        Request { method: self.method, url: url.to_string(), state: PhantomData }
    }
}
impl Request<Ready> {
    fn send(self) -> String {
        format!("{} {} -> 200", self.method, self.url)
    }
}

#[derive(Debug, PartialEq)]
struct Matrix<const R: usize, const C: usize>([[i32; C]; R]);

impl<const R: usize, const C: usize> Matrix<R, C> {
    fn times<const N: usize>(&self, other: &Matrix<C, N>) -> Matrix<R, N> {
        Matrix(std::array::from_fn(|r| {
            std::array::from_fn(|n| (0..C).map(|c| self.0[r][c] * other.0[c][n]).sum())
        }))
    }
}

fn main() {
    println!("{}", Request::new("GET").url("/lessons").send());

    let a = Matrix([[1, 2, 3], [4, 5, 6]]); // 2 by 3
    let b = Matrix([[1], [0], [2]]); // 3 by 1
    println!("{:?}", a.times(&b)); // 2 by 1; b.times(&a) would not compile
    println!("The state costs {} bytes", size_of::<PhantomData<Ready>>());
}
