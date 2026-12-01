//! The index: every markdown file under the working directory, as a tree of rows to pick one from.
//!
//! The directories are unfurled, each child under its parent drawn with `|->` (`\->` for the last), and a line of
//! `|` down the side of every directory still going on:
//!
//! ```text
//! wildbang/
//! |-> BOOK/
//! |   |-> 0-dream.bangex.md
//! |   \-> 1-arrows.bangex.md
//! \-> BOOK.bangex.md
//! ```
//!
//! A directory is bold, a file plain; the files are what can be picked, each with the row it is on.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::page::{COLUMNS, Ink, Row, Style};

/// The tree of rows, and each file with the row it is on.
pub struct Index {
    pub rows: Vec<Row>,
    pub files: Vec<(PathBuf, usize)>,
}

/// A directory: its directories and its files, by name.
#[derive(Default)]
struct Directory {
    directories: BTreeMap<String, Directory>,
    files: Vec<String>,
}

impl Directory {
    /// Its children in order, names compared without case: each a name and, for a directory, what is in it.
    fn children(&self) -> Vec<(&str, Option<&Directory>)> {
        let mut children: Vec<(&str, Option<&Directory>)> = self.directories.iter().map(|(name, d)| (name.as_str(), Some(d))).collect();
        children.extend(self.files.iter().map(|name| (name.as_str(), None)));
        children.sort_by_key(|(name, _)| (name.to_lowercase(), name.to_string()));
        children
    }
}

/// A row of what its ancestors draw down the side, plain, and a name in a style, at most a page wide: what is
/// longer ends in `…`.
fn row(side: &str, name: &str, style: Style) -> Row {
    let mut cells: Vec<(char, Style)> = side.chars().map(|c| (c, Style::Plain)).chain(name.chars().map(|c| (c, style))).collect();
    if cells.len() > COLUMNS {
        cells.truncate(COLUMNS - 1);
        cells.push(('…', Style::Plain));
    }
    Row { scale: 1.0, ink: Ink::Text, cells }
}

/// The index of the markdown files under a directory, said under a name (the directory's own, or `.`).
pub fn of(root: &Path) -> Index {
    let files = super::markdown_files(root);
    let mut tree = Directory::default();
    for file in &files {
        let parts: Vec<String> = file.iter().map(|p| p.to_string_lossy().to_string()).collect();
        let (name, directories) = parts.split_last().expect("a file has a name");
        let mut at = &mut tree;
        for directory in directories {
            at = at.directories.entry(directory.clone()).or_default();
        }
        at.files.push(name.clone());
    }
    let name = root.canonicalize().ok().and_then(|r| r.file_name().map(|n| n.to_string_lossy().to_string())).unwrap_or(".".into());
    let mut index = Index { rows: Vec::new(), files: Vec::new() };
    let title = format!("{name}: its markdown, {} files", files.len());
    index.rows.push(Row { scale: 1.2, ink: Ink::Heading, cells: title.chars().map(|c| (c, Style::Bold)).collect() });
    index.rows.push(Row { scale: 1.0, ink: Ink::Text, cells: Vec::new() });
    index.rows.push(row("", &format!("{name}/"), Style::Bold));
    unfurl(&tree, "", &PathBuf::new(), &mut index);
    index
}

/// A directory's children as rows, each begun by what its ancestors draw down the side.
fn unfurl(directory: &Directory, side: &str, path: &Path, index: &mut Index) {
    let children = directory.children();
    for (k, (name, inner)) in children.iter().enumerate() {
        let last = k + 1 == children.len();
        let begun = format!("{side}{}", if last { "\\-> " } else { "|-> " });
        let path = path.join(name);
        match inner {
            Some(inner) => {
                index.rows.push(row(&begun, &format!("{name}/"), Style::Bold));
                unfurl(inner, &format!("{side}{}", if last { "    " } else { "|   " }), &path, index);
            }
            None => {
                index.files.push((path, index.rows.len()));
                index.rows.push(row(&begun, name, Style::Plain));
            }
        }
    }
}
