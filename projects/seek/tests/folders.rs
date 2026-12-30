use std::fs;
use std::path::PathBuf;

use seek::{Query, search};

struct TempDir(PathBuf);
impl TempDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("seek-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
    fn write(&self, path: &str, content: &[u8]) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn walks_folders_and_skips_what_it_should() {
    let dir = TempDir::new("walk");
    dir.write("a.rs", b"needle");
    dir.write("deep/b.txt", b"hay\nneedle needle");
    dir.write("target/c.rs", b"needle");
    dir.write(".git/d.rs", b"needle");
    dir.write("binary.rs", &[0xff, 0xfe, 0x00]);
    let query = Query::new("needle").unwrap();

    let all = search(&dir.0, &query, None).unwrap();
    let names: Vec<_> = all.files.iter().map(|f| f.path.strip_prefix(&dir.0).unwrap().to_str().unwrap()).collect();
    assert_eq!(names, ["a.rs", "deep/b.txt"]);
    assert_eq!(all.files[1].hits[0].ranges.len(), 2);

    assert_eq!(search(&dir.0, &query, Some("rs")).unwrap().files.len(), 1);
    assert_eq!(search(&dir.0.join("a.rs"), &query, None).unwrap().files.len(), 1);
    assert!(search(&dir.0.join("missing"), &query, None).is_err());
}
