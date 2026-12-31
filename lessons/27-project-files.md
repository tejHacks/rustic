# Project: A tiny file system
stage: Bigger programs
learn: Design a tree of data with an enum
learn: Walk through it with recursion
learn: Keep the details private inside a module

You'll build a small file system that lives in memory, with folders inside folders. You can make folders, write files, read them, and ask how big everything is.

## The design

```text
Folder("/")
├── Folder("docs")
│   ├── File("todo.txt", "buy milk")
│   └── Folder("old")
└── File("hello.txt", "hi")
```

- A node is a file or a folder, so it's an enum.
- A folder holds named nodes. A `BTreeMap<String, Node>` finds them by name and keeps them in alphabetical order.
- Everything sits in a module, `disk`. Outside code can only use the methods marked `pub`.

## Walking a path

`"docs/old/a.txt"` means: start at the root, step into `docs`, step into `old`, find `a.txt`. Here's how to step down while changing things, which is the hard part. `current` is a `&mut` that moves deeper on every turn:

```rust
use std::collections::BTreeMap;

#[derive(Default, Debug)]
struct Folder {
    inside: BTreeMap<String, Folder>,
}

fn main() {
    let mut root = Folder::default();
    let mut current = &mut root;
    for name in "docs/old".split('/') {
        current = current.inside.entry(name.to_string()).or_default();
    }
    println!("{root:?}");
}
```
```output
Folder { inside: {"docs": Folder { inside: {"old": Folder { inside: {} }} }} }
```

## The errors

- `NotFound` when something on the path doesn't exist
- `NotAFolder` when you try to step into a file, or list one
- `NotAFile` when you try to read a folder, or write over one

> Look at the pieces before you start. `make_folder` and `write` go down the path and may change things. `read`, `list` and `size` only look.

? Why keep `Node` private?
= The rest of the program then can't depend on how files are stored. You could switch to something faster later and break nobody's code.

# Exercise: Build the disk

A helper called `find` does the looking for `read`, `list` and `size`, so write that first. The empty path `""` means the root.

hint: `find`: start with `let mut current = &self.root;` and loop over `parts(path)`. For each name: `let Node::Folder(inside) = current else { return Err(DiskError::NotAFolder) };` then `current = inside.get(name).ok_or(DiskError::NotFound)?;`
hint: `folder_mut` is the same with `&mut`, but it creates what's missing: `current = inside.entry(name.to_string()).or_insert_with(Node::empty);`. At the end, it returns the map inside the last folder.
hint: `write`: split the path with `path.rsplit_once('/').unwrap_or(("", path))` into the folder and the file's name. If that name is already a folder, it's `NotAFile`.
hint: `total` is recursive: a file is `text.len()`, and a folder is the sum of `total` for everything inside.

```start
mod disk {
    use std::collections::BTreeMap;

    #[derive(Debug, PartialEq)]
    pub enum DiskError {
        NotFound,
        NotAFolder,
        NotAFile,
    }

    enum Node {
        File(String),
        Folder(BTreeMap<String, Node>),
    }

    impl Node {
        fn empty() -> Node {
            Node::Folder(BTreeMap::new())
        }

        /// The size of a file, or of everything in a folder.
        fn total(&self) -> usize {
            todo!()
        }
    }

    pub struct Disk {
        root: Node,
    }

    /// The names in a path. An empty path has none.
    fn parts(path: &str) -> impl Iterator<Item = &str> {
        path.split('/').filter(|p| !p.is_empty())
    }

    impl Disk {
        pub fn new() -> Disk {
            Disk { root: Node::empty() }
        }

        fn find(&self, path: &str) -> Result<&Node, DiskError> {
            todo!()
        }

        /// What's in a folder, to be changed. Makes the folders that are missing.
        fn folder_mut(&mut self, path: &str) -> Result<&mut BTreeMap<String, Node>, DiskError> {
            todo!()
        }

        pub fn make_folder(&mut self, path: &str) -> Result<(), DiskError> {
            todo!()
        }

        /// Writes a file, and makes its folders if needed.
        pub fn write(&mut self, path: &str, text: &str) -> Result<(), DiskError> {
            todo!()
        }

        pub fn read(&self, path: &str) -> Result<&str, DiskError> {
            todo!()
        }

        /// The names in a folder, in order. Folders end with a `/`.
        pub fn list(&self, path: &str) -> Result<Vec<String>, DiskError> {
            todo!()
        }

        pub fn size(&self, path: &str) -> Result<usize, DiskError> {
            todo!()
        }
    }
}

use disk::{Disk, DiskError};

fn main() -> Result<(), DiskError> {
    let mut disk = Disk::new();
    disk.write("hello.txt", "hi")?;
    disk.write("docs/todo.txt", "buy milk")?;
    disk.make_folder("docs/old")?;

    println!("{:?}", disk.list("")?);
    println!("{:?}", disk.list("docs")?);
    println!("{}", disk.read("docs/todo.txt")?);
    println!("{} bytes", disk.size("")?);
    println!("{:?}", disk.read("docs"));
    Ok(())
}
```
```solution
mod disk {
    use std::collections::BTreeMap;

    #[derive(Debug, PartialEq)]
    pub enum DiskError {
        NotFound,
        NotAFolder,
        NotAFile,
    }

    enum Node {
        File(String),
        Folder(BTreeMap<String, Node>),
    }

    impl Node {
        fn empty() -> Node {
            Node::Folder(BTreeMap::new())
        }

        /// The size of a file, or of everything in a folder.
        fn total(&self) -> usize {
            match self {
                Node::File(text) => text.len(),
                Node::Folder(inside) => inside.values().map(|node| node.total()).sum(),
            }
        }
    }

    pub struct Disk {
        root: Node,
    }

    /// The names in a path. An empty path has none.
    fn parts(path: &str) -> impl Iterator<Item = &str> {
        path.split('/').filter(|p| !p.is_empty())
    }

    impl Disk {
        pub fn new() -> Disk {
            Disk { root: Node::empty() }
        }

        fn find(&self, path: &str) -> Result<&Node, DiskError> {
            let mut current = &self.root;
            for name in parts(path) {
                let Node::Folder(inside) = current else {
                    return Err(DiskError::NotAFolder);
                };
                current = inside.get(name).ok_or(DiskError::NotFound)?;
            }
            Ok(current)
        }

        /// What's in a folder, to be changed. Makes the folders that are missing.
        fn folder_mut(&mut self, path: &str) -> Result<&mut BTreeMap<String, Node>, DiskError> {
            let mut current = &mut self.root;
            for name in parts(path) {
                let Node::Folder(inside) = current else {
                    return Err(DiskError::NotAFolder);
                };
                current = inside.entry(name.to_string()).or_insert_with(Node::empty);
            }
            match current {
                Node::Folder(inside) => Ok(inside),
                Node::File(_) => Err(DiskError::NotAFolder),
            }
        }

        pub fn make_folder(&mut self, path: &str) -> Result<(), DiskError> {
            self.folder_mut(path)?;
            Ok(())
        }

        /// Writes a file, and makes its folders if needed.
        pub fn write(&mut self, path: &str, text: &str) -> Result<(), DiskError> {
            let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
            let inside = self.folder_mut(folder)?;
            if let Some(Node::Folder(_)) = inside.get(name) {
                return Err(DiskError::NotAFile);
            }
            inside.insert(name.to_string(), Node::File(text.to_string()));
            Ok(())
        }

        pub fn read(&self, path: &str) -> Result<&str, DiskError> {
            match self.find(path)? {
                Node::File(text) => Ok(text),
                Node::Folder(_) => Err(DiskError::NotAFile),
            }
        }

        /// The names in a folder, in order. Folders end with a `/`.
        pub fn list(&self, path: &str) -> Result<Vec<String>, DiskError> {
            let Node::Folder(inside) = self.find(path)? else {
                return Err(DiskError::NotAFolder);
            };
            Ok(inside
                .iter()
                .map(|(name, node)| match node {
                    Node::File(_) => name.clone(),
                    Node::Folder(_) => format!("{name}/"),
                })
                .collect())
        }

        pub fn size(&self, path: &str) -> Result<usize, DiskError> {
            Ok(self.find(path)?.total())
        }
    }
}

use disk::{Disk, DiskError};

fn main() -> Result<(), DiskError> {
    let mut disk = Disk::new();
    disk.write("hello.txt", "hi")?;
    disk.write("docs/todo.txt", "buy milk")?;
    disk.make_folder("docs/old")?;

    println!("{:?}", disk.list("")?);
    println!("{:?}", disk.list("docs")?);
    println!("{}", disk.read("docs/todo.txt")?);
    println!("{} bytes", disk.size("")?);
    println!("{:?}", disk.read("docs"));
    Ok(())
}
```
```check
a new disk is empty: Disk::new().list("") => Ok(vec![])
writes and reads a file: { let mut d = Disk::new(); d.write("a.txt", "hi").unwrap(); d.read("a.txt").map(|t| t.to_string()) } => Ok("hi".to_string())
writing again replaces it: { let mut d = Disk::new(); d.write("a", "old").unwrap(); d.write("a", "new").unwrap(); d.read("a").map(|t| t.to_string()) } => Ok("new".to_string())
makes the folders on the way: { let mut d = Disk::new(); d.write("x/y/a.txt", "hi").unwrap(); d.list("x") } => Ok(vec!["y/".to_string()])
lists in order: { let mut d = Disk::new(); d.write("b", "").unwrap(); d.make_folder("a").unwrap(); d.list("") } => Ok(vec!["a/".to_string(), "b".to_string()])
adds up the sizes: { let mut d = Disk::new(); d.write("a", "123").unwrap(); d.write("x/y/b", "45").unwrap(); (d.size(""), d.size("x")) } => (Ok(5), Ok(2))
missing things aren't found: (Disk::new().read("nope").is_err(), Disk::new().list("nope")) => (true, Err(DiskError::NotFound))
can't read a folder: { let mut d = Disk::new(); d.make_folder("a").unwrap(); d.read("a").map(|t| t.to_string()) } => Err(DiskError::NotAFile)
can't write over a folder: { let mut d = Disk::new(); d.make_folder("a").unwrap(); d.write("a", "x") } => Err(DiskError::NotAFile)
can't step into a file: { let mut d = Disk::new(); d.write("a", "x").unwrap(); (d.write("a/b", "y"), d.list("a")) } => (Err(DiskError::NotAFolder), Err(DiskError::NotAFolder))
```
