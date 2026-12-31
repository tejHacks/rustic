# Rustic

Learn Rust from your first line to writing your own small language. Each lesson explains one idea with examples you can run, then gives you exercises that are checked for you.

**Use it now: https://rustic-olateju.web.app** (nothing to install)

## How to use it

1. **Open a lesson.** Start with "Hello, world" on the left, or pick any topic. Click a topic's name to open or close it, and ☰ to hide the whole list.
2. **Read and run.** Every example has a **Run it** button. It opens in the editor on the right, where you can change it and run it again. Breaking things on purpose is a good way to learn.
3. **Do the exercises.** They're the tabs at the top of each lesson. Write your answer in the editor and press **Check**. Each check tells you what it expected and what your code gave.
4. **Stuck?** Open the hints one at a time. There's a full solution under them.
5. **Build the project** at the end of each group. It uses everything from the lessons before it.

⌘ Enter (Ctrl Enter on Windows and Linux) runs an example or checks an exercise. **Start again** brings back the original code. Your answers and progress are saved in your browser, on that device only.

## What you'll learn

| Group | Lessons | Project |
| --- | --- | --- |
| Basics | Printing, variables, data types, functions, decisions and loops | Shop receipt |
| Owning data | Ownership, borrowing, text and slices, structs | Library desk |
| Choices and errors | Enums, `Option`, `Result`, lists and maps | Expense tracker |
| Reusable code | Generics, traits, lifetimes, closures, iterators | Gradebook |
| Bigger programs | Modules, testing, `Box`, `Rc` and `RefCell` | A tiny file system |
| Doing things at once | Threads, shared state, async | A thread pool |
| Advanced | Trait objects, macros, type state, unsafe | Your own language |

That's 29 lessons, 7 projects and 90 exercises.

## Run it on your computer

    ./run.sh

Then open http://localhost:4500. Press Ctrl+C to stop it. Here your code runs on your own computer, so it's faster than the website and works offline.

You need Rust, Node 22 or newer, and the WebAssembly target (once):

    rustup target add wasm32-unknown-unknown

## What's inside

| Folder | What it is |
| --- | --- |
| `lessons/` | The course. One Markdown file per lesson, with its examples, exercises and checks. |
| `server/` | The Rustic app. Serves the React app, compiles and runs your code, and searches it. Uses Axum and Tokio. |
| `projects/life/` | Project 1: Conway's Game of Life, compiled to WebAssembly and drawn by React. |
| `projects/seek/` | Project 2: a multi-threaded text search, as a command and a library. |
| `web/` | The React app. |

To read the code after the course, go in this order: `life/src/lib.rs`, `seek/src/lib.rs`, `server/src/runner.rs`, `server/src/api.rs`.

## Use Seek in your terminal

    cargo install --path projects/seek
    seek "fn main" ~/Developer --ext rs

## Add a lesson

[docs/lessons.md](docs/lessons.md) explains the format. The tests run every example, solution and starting point, so a lesson can't ship with code that doesn't work.

## Work on it

    cargo run -p rustic          # terminal 1
    npm --prefix web run dev     # terminal 2, then open the address it prints
    cargo test --workspace
    npm --prefix web test

## Safety

Rustic runs whatever is in the editor, so it only listens on your own computer and refuses requests from other websites. Programs stop after 5 seconds. On a Mac they also run without network access and can't change files, but they can still read them. On other systems there is no such sandbox, so only run code you trust. Don't put this server on the internet.

## The hosted site

The site has no Rustic server. `web/src/hosted.ts` replaces it: lessons are plain files, search runs in the browser, and code runs in the [Rust Playground](https://play.rust-lang.org)'s sandbox.

    npm --prefix web run build:hosted
    npx firebase deploy --only hosting --project rustic-olateju

## License

[MIT](LICENSE)
