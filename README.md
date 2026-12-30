# Rustic

Learn Rust from hello world to advanced in a React app, by running real Rust.

## Run it

    ./run.sh

Then open http://localhost:4500. Press Ctrl+C to stop it.

You need Rust, Node 22 or newer, and the WebAssembly target (once):

    rustup target add wasm32-unknown-unknown

## What's inside

| Folder | What it is |
| --- | --- |
| `lessons/` | 30 lessons. Each is one Rust file: a `//!` header with the text, then the code. |
| `server/` | The Rustic app. Serves the React app, compiles and runs your code, and searches it. Uses Axum and Tokio. |
| `projects/life/` | Project 1: Conway's Game of Life, compiled to WebAssembly and drawn by React. |
| `projects/seek/` | Project 2: a multi-threaded text search, as a command and a library. |
| `web/` | The React app. |

To read the code after the course, go in this order: `life/src/lib.rs`, `seek/src/lib.rs`, `server/src/runner.rs`, `server/src/api.rs`.

## Use Seek in your terminal

    cargo install --path projects/seek
    seek "fn main" ~/Developer --ext rs

## Add a lesson

Copy a file in `lessons/`, give it the next number, and restart. The tests check that every lesson compiles without warnings and runs.

## Work on it

    cargo run -p rustic          # terminal 1
    npm --prefix web run dev     # terminal 2, then open the address it prints
    cargo test --workspace

## Safety

Rustic runs whatever is in the editor, so it only listens on your own computer and refuses requests from other websites. Programs stop after 5 seconds. On a Mac they also run without network access and can't change files, but they can still read them. On other systems there is no such sandbox, so only run code you trust. Don't put this server on the internet.

## The hosted site

The site has no Rustic server. `web/src/hosted.ts` replaces it: lessons are plain files, search runs in the browser, and code runs in the [Rust Playground](https://play.rust-lang.org)'s sandbox.

    npm --prefix web run build:hosted
    npx firebase deploy --only hosting --project rustic-olateju

## License

[MIT](LICENSE)
