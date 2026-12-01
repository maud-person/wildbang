//! What a whole book knows before any page of it is read, as LaTeX keeps it in its `.aux`: every number it gives, in
//! order; what each label stands for; the works it cites, in the order first cited; and where each of its pages
//! begins. Three walks over the text find it and use it:
//!
//! - **expanded**: each `\include{name}` said as the page `name.bangex.md`, marked where it begins (`\page{…}`), and
//!   where the page it was included in goes on;
//! - **gathered**: the book's numbers, labels, citations and pages, found without evaluating anything;
//! - **written**: each `\ref` written as the number its label stands for (`??` where none does), each `\cite` as its
//!   works' numbers, and `\bibliography{name}` as the works cited, from `name.bib` (`bib`).
//!
//! A chapter that says its book (`% book: BOOK.bangex.md`) is read against the book's gathering, from where its own
//! page begins there: numbered, referred and cited as it is in the book.

use std::path::{Path, PathBuf};

use super::latex::{ended, group, walked};
use super::{Counted, bib, counts};

/// What a book knows: the numbers it gives, in order (each form `FORMS` says is counted, as `read` meets them); each label and the number it stands for; the works cited, in the order first cited, and
/// whether every work is to be listed (`\nocite{*}`); and each page, with how many numbers come before it.
#[derive(Default, Debug)]
pub struct Book {
    pub numbers: Vec<String>,
    pub labels: Vec<(String, String)>,
    pub cited: Vec<String>,
    pub every: bool,
    pub pages: Vec<(PathBuf, usize)>,
}

/// A page's text, whole, and the book it is read against: its own gathering, or, for a chapter that says its book,
/// the book's; and how many of the book's numbers come before the page.
pub fn whole(path: &Path, text: &str) -> (String, Book, usize) {
    let found = path.canonicalize().unwrap_or(path.to_path_buf());
    let own = expanded(text, &mut vec![found.clone()]);
    let book = text.lines().find_map(|line| line.trim().strip_prefix("% book:").map(|book| book.trim().to_string()));
    if let Some(book) = book.and_then(|book| crate::read::permitted(&book, "md").ok()).filter(|book| *book != found)
        && let Ok(said) = std::fs::read_to_string(&book)
    {
        let book = gathered(&expanded(&said, &mut vec![book]));
        if let Some(&(_, first)) = book.pages.iter().find(|(page, _)| *page == found) {
            return (own, book, first);
        }
    }
    let book = gathered(&own);
    (own, book, 0)
}

/// A text with each page it includes said in its place, marked where it begins (`\page{path}`) and where the page
/// around it goes on; a page that cannot be read, or that would include itself, kept as said, why beside it. `within`
/// is the pages being included, the outermost first.
fn expanded(text: &str, within: &mut Vec<PathBuf>) -> String {
    walked(text, &mut |command, chars, end| {
        let (name, after) = group(chars, end).filter(|_| command == "include")?;
        let path = if name.ends_with(".md") { name.clone() } else { format!("{}.bangex.md", name.trim()) };
        let page = crate::read::permitted(&path, "md").and_then(|found| match within.contains(&found) {
            true => Err(format!("{path} would include itself")),
            false => std::fs::read_to_string(&found).map(|text| (found, text)).map_err(|e| format!("{path}: {e}")),
        });
        let said = match page {
            Ok((found, text)) => {
                within.push(found.clone());
                let page = expanded(&text, within);
                within.pop();
                let around = within.last().map(|p| p.display().to_string()).unwrap_or_default();
                format!("\n\\page{{{}}}\n{page}\n\\page{{{around}}}\n", found.display())
            }
            Err(why) => format!("\\textbf{{\\textbackslash{{}}include\\{{{name}\\}}}}: {why}"),
        };
        Some((said, after))
    })
}

/// What a text knows, as a book: its numbers, labels, citations and pages.
pub fn gathered(text: &str) -> Book {
    let (mut book, mut numbering, mut last) = (Book::default(), Numbering::default(), String::new());
    walked(text, &mut |name, chars, end| {
        let said = group(chars, end);
        let number = match (name, &said) {
            ("chapter" | "section" | "subsection", Some(_)) => counts(name, "").map(|counted| numbering.next(counted)),
            ("begin", Some((env, after))) => {
                let body: String = chars[*after..ended(chars, env, *after).0].iter().collect();
                counts(env, &body).map(|counted| numbering.next(counted))
            }
            ("appendix", _) => {
                numbering = Numbering { appendix: true, ..Numbering::default() };
                None
            }
            ("label", Some((key, _))) => {
                book.labels.push((key.trim().to_string(), last.trim_end_matches('.').to_string()));
                None
            }
            ("cite" | "nocite", _) => {
                let keys = cited(chars, end).map_or(String::new(), |(_, keys, _)| keys);
                for key in keys.split(',').map(str::trim).filter(|key| !key.is_empty()) {
                    match key {
                        "*" => book.every = true,
                        key if !book.cited.iter().any(|k| k == key) => book.cited.push(key.to_string()),
                        _ => {}
                    }
                }
                None
            }
            ("page", Some((path, _))) => {
                book.pages.push((PathBuf::from(path), book.numbers.len()));
                None
            }
            _ => None,
        };
        if let Some(number) = number {
            book.numbers.push(number.clone());
            last = number;
        }
        None
    });
    book
}

/// A citation's note (`\cite[§4.1.7]{…}`), its keys, and where it ends, from where the command's name ends.
fn cited(chars: &[char], end: usize) -> Option<(Option<String>, String, usize)> {
    let close = (chars.get(end) == Some(&'[')).then(|| (end..chars.len()).find(|&j| chars[j] == ']')).flatten();
    let (note, at) = close.map_or((None, end), |close| (Some(chars[end + 1..close].iter().collect::<String>()), close + 1));
    let (keys, after) = group(chars, at)?;
    Some((note, keys, after))
}

/// A text with what its book knows written in: each `\ref`, each `\cite` (and `\nocite`, as nothing), each `\label`
/// (as nothing), and `\bibliography{name}` as LaTeX's list of the works cited, `\begin{thebibliography}`, a `\bibitem`
/// a work, each set from its entry in `name.bib` as BibTeX's plain styles set it; every entry, where every work is.
pub fn written(text: &str, book: &Book) -> String {
    walked(text, &mut |name, chars, end| match name {
        "label" => group(chars, end).map(|(_, after)| (String::new(), after)),
        "ref" => group(chars, end).map(|(key, after)| {
            (book.labels.iter().find(|(k, _)| *k == key.trim()).map_or("??".to_string(), |(_, number)| number.clone()), after)
        }),
        "cite" | "nocite" => cited(chars, end).map(|(note, keys, after)| {
            let numbers = keys.split(',').filter_map(|key| book.cited.iter().position(|k| k == key.trim())).map(|p| (p + 1).to_string());
            let said: Vec<String> = numbers.chain(note.map(|note| note.trim().to_string())).collect();
            (if name == "cite" { format!("[{}]", said.join(", ")) } else { String::new() }, after)
        }),
        "bibliography" => group(chars, end).map(|(name, after)| (bibliography(&name, book), after)),
        _ => None,
    })
}

/// The works a book cites, from a `.bib` file, as LaTeX's list of them; or, where it cannot be read, why.
fn bibliography(name: &str, book: &Book) -> String {
    let path = if name.ends_with(".bib") { name.to_string() } else { format!("{name}.bib") };
    let entries =
        match crate::read::permitted(&path, "bib").and_then(|found| std::fs::read_to_string(found).map_err(|e| format!("{path}: {e}"))) {
            Ok(text) => bib::read(&text),
            Err(why) => return format!("\\textbf{{\\textbackslash{{}}bibliography\\{{{name}\\}}}}: {why}"),
        };
    let cited = book.cited.iter().filter_map(|key| entries.iter().find(|e| e.key == *key));
    let rest = entries.iter().filter(|e| book.every && !book.cited.contains(&e.key));
    let items: String = cited.chain(rest).map(|entry| format!("\\bibitem{{{}}} {}\n", entry.key, bib::set(entry))).collect();
    format!("\\begin{{thebibliography}}{{99}}\n{items}\\end{{thebibliography}}\n")
}

/// How far a book's numbering has come: the chapters begun, whether they are the appendices, and in the chapter, its
/// sections and subsections, and what it counts apart (claims, exercises, figures). What is numbered is `FORMS`'s to
/// say. Outside any chapter, sections are numbered from 0, as an article's are here.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Numbering {
    chapters: usize,
    appendix: bool,
    in_chapter: bool,
    sections: [usize; 2],
    sectioned: bool,
    counted: [usize; 3],
}

impl Numbering {
    /// The next number of a kind, as said.
    fn next(&mut self, counted: Counted) -> String {
        match counted {
            Counted::Chapter => self.chaptered(),
            Counted::Section => self.sectioned(1),
            Counted::Subsection => self.sectioned(2),
            Counted::Claim => self.counted(0),
            Counted::Exercise => self.counted(1),
            Counted::Figure => self.counted(2),
        }
    }

    /// The chapter's number as said: 0, 1, … or, among the appendices, A, B, …
    fn chapter(&self) -> String {
        let k = self.chapters.saturating_sub(1);
        match self.appendix {
            true => char::from(b'A' + (k % 26) as u8).to_string(),
            false => k.to_string(),
        }
    }

    /// A chapter begun, and its number: its sections and what it counts, counted afresh.
    fn chaptered(&mut self) -> String {
        *self = Numbering { chapters: self.chapters + 1, appendix: self.appendix, in_chapter: true, ..Numbering::default() };
        self.chapter()
    }

    /// A section (level 1) or a subsection (2) begun, and its number as said.
    fn sectioned(&mut self, level: usize) -> String {
        match (level, self.in_chapter) {
            (1, true) => {
                self.sections = [self.sections[0] + 1, 0];
                format!("{}.{}", self.chapter(), self.sections[0])
            }
            (_, true) => {
                self.sections[1] += 1;
                format!("{}.{}.{}", self.chapter(), self.sections[0], self.sections[1])
            }
            // Numbered from 0: the first section is 0, its first subsection 0.1.
            (1, false) => {
                if self.sectioned {
                    self.sections[0] += 1;
                }
                (self.sectioned, self.sections[1]) = (true, 0);
                format!("{}.", self.sections[0])
            }
            (_, false) => {
                self.sections[1] += 1;
                format!("{}.{}", self.sections[0], self.sections[1])
            }
        }
    }

    /// The next of what a chapter counts apart (claims, exercises, figures, by their place), as said: in a chapter,
    /// after the chapter's number.
    fn counted(&mut self, kind: usize) -> String {
        self.counted[kind] += 1;
        let count = self.counted[kind];
        match self.in_chapter {
            true => format!("{}.{count}", self.chapter()),
            false => count.to_string(),
        }
    }
}
