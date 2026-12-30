//! A small, fast text search that uses every CPU core and no dependencies.

use std::fs;
use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// What to look for. Lowercase queries ignore case; a capital letter makes them exact.
pub struct Query {
    text: String,
    ignore_case: bool,
}

impl Query {
    /// Returns `None` for an empty query, which would match everywhere.
    pub fn new(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| Query {
            text: text.to_string(),
            ignore_case: !text.chars().any(|c| c.is_ascii_uppercase()),
        })
    }

    /// Byte ranges of every match in a line.
    fn find(&self, line: &str) -> Vec<Range<usize>> {
        let ranges = |line: &str| line.match_indices(&self.text).map(|(at, m)| at..at + m.len()).collect();
        // ASCII lowercasing never changes byte lengths, so the ranges stay valid.
        if self.ignore_case { ranges(&line.to_ascii_lowercase()) } else { ranges(line) }
    }
}

#[derive(Debug, PartialEq)]
pub struct Hit {
    /// Counted from 1, the way editors do.
    pub line: usize,
    pub text: String,
    pub ranges: Vec<Range<usize>>,
}

#[derive(Debug)]
pub struct FileHits {
    pub path: PathBuf,
    pub hits: Vec<Hit>,
}

#[derive(Debug, Default)]
pub struct Report {
    pub files: Vec<FileHits>,
    pub searched: usize,
}

pub fn search_text(text: &str, query: &Query) -> Vec<Hit> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let ranges = query.find(line);
            (!ranges.is_empty()).then(|| Hit { line: i + 1, text: line.to_string(), ranges })
        })
        .collect()
}

/// Every file `search` would look at, in order.
pub fn files(root: &Path, extension: Option<&str>) -> io::Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    collect(root, extension, &mut paths)?;
    paths.sort();
    Ok(paths)
}

/// Searches a file or folder. `extension` limits it to files such as "rs".
pub fn search(root: &Path, query: &Query, extension: Option<&str>) -> io::Result<Report> {
    let mut paths = Vec::new();
    if fs::metadata(root)?.is_dir() {
        collect(root, extension, &mut paths)?;
    } else {
        paths.push(root.to_path_buf());
    }

    // Each thread takes the next unsearched file until none are left.
    let next = AtomicUsize::new(0);
    let workers = thread::available_parallelism().map_or(4, |n| n.get()).min(paths.len().max(1));
    let mut files: Vec<FileHits> = thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut found = Vec::new();
                    while let Some(path) = paths.get(next.fetch_add(1, Ordering::Relaxed)) {
                        // Files that are binary or unreadable are skipped.
                        let Ok(text) = fs::read_to_string(path) else { continue };
                        let hits = search_text(&text, query);
                        if !hits.is_empty() {
                            found.push(FileHits { path: path.clone(), hits });
                        }
                    }
                    found
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().expect("a search thread panicked")).collect()
    });
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Report { files, searched: paths.len() })
}

fn collect(dir: &Path, extension: Option<&str>, paths: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        let path = entry.path();
        let kind = entry.file_type()?; // does not follow links, so loops are impossible
        if kind.is_dir() {
            // One private folder shouldn't end the whole search.
            let _ = collect(&path, extension, paths);
        } else if kind.is_file() && extension.is_none_or(|want| path.extension().is_some_and(|e| e == want)) {
            paths.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str, query: &str) -> Vec<usize> {
        search_text(text, &Query::new(query).unwrap()).iter().map(|h| h.line).collect()
    }

    #[test]
    fn capitals_make_it_exact() {
        assert_eq!(lines("Rust\nrust\nRUST", "rust"), [1, 2, 3]);
        assert_eq!(lines("Rust\nrust\nRUST", "Rust"), [1]);
    }

    #[test]
    fn ranges_point_at_the_match_even_after_accents() {
        let hits = search_text("Olá, World world", &Query::new("world").unwrap());
        let found: Vec<_> = hits[0].ranges.iter().map(|r| &hits[0].text[r.clone()]).collect();
        assert_eq!(found, ["World", "world"]);
    }

    #[test]
    fn empty_query_is_refused() {
        assert!(Query::new("").is_none());
    }
}
