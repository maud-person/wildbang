//! The `.bangex.md` page: a file named as markdown is, so that every reader of markdown finds it, and written in
//! LaTeX, a little of it, set in Latin Modern as a LaTeX article sets its pages.
//!
//! What is read:
//!
//! ```text
//! \title{…} \subtitle{…} \author{…} \date{…}   said once, in any order, and set by \maketitle
//! \begin{abstract} … \end{abstract}           its paragraphs narrower and a little smaller, under "Abstract"
//! \begin{quote} … \end{quote}                 a quotation, as narrow, in italic; a last paragraph begun `---` its
//!                                             source, flush right: an epigraph
//! \chapter{…} \section{…} \subsection{…}      numbered: chapters from 0, their sections 1.1, 1.2; outside any
//!                                             chapter, sections from 0, as an article's
//! \paragraph{…}                               a heading under a subsection, with no number
//! \appendix                                   the chapters after it lettered: A, B, …
//! \tableofcontents                            the chapters and their sections, as the page says them
//! \include{BOOK/1-arrows}                     another page said here (`book`)
//! \label{key} \ref{key}                       the number of what a label stands in; `??` where none says it
//! \cite{key} \cite[§4.1.7]{key} \nocite{key}  "[3]", "[3, §4.1.7]": works numbered in the order first cited
//! \bibliography{BOOK/references}              the works cited, from a BibTeX file, under "References" (`bib`)
//! \textbf{…} \emph{…} \textit{…} \texttt{…}   bold, italic; the last upright (no mono in a line yet)
//! \footnote{…}                                a note: its number raised where it stands, in a paragraph; its text
//!                                             under a rule where the section ends, numbered from 1 a chapter;
//!                                             elsewhere (an item, a claim, a table) kept as written
//! \\  ~  --  ---  ``  ''                       a line broken, a space that does not break, dashes, quotes
//! \S \P \ldots \dag \copyright \textbar \textless \textgreater \textbackslash, and \& \% \$ \# \_ \{ \}
//! $…$  \[…\]                                   math, inline and displayed, laid out by TeX's rules
//! \begin{itemize} \item … \end{itemize}        items, bulleted; enumerate, numbered
//! \begin{lemma} … \end{lemma}                  theorem, definition too, numbered together, by the chapter;
//!                                             \begin{exercise} numbered apart, its body upright
//! \begin{tabular}{lrc} … \end{tabular}         a table: a column a letter, cells by &, rows by \\, rules by \hline
//! \begin{verbatim} … \end{verbatim}           lines kept as written, in Latin Modern Mono
//! \begin{bang} … \end{bang}                   bangscript, said as the page is read, each form with what it came
//!                                             to under it; [provides std] after it, a library's text (`lang::library`)
//! \begin{figure} … \caption{…} \end{figure}   bangscript that draws a picture, only the picture shown, its caption
//!                                             under it; with no caption, not numbered
//! % bang: use std geometry, % bang: fresh     libraries used for the bang blocks after; or said from nothing again
//! % …                                         a remark, to the end of its line
//! ```
//!
//! A page's bangscript is said in one scope, from its first block to its last (`said`), starting from nothing but
//! what the language knows; an included page in a scope of its own. A heading may be said so that markdown's readers
//! see it as one too: the command on one line, `#`s and the text on the next, the brace on its own; the `#`s are
//! dropped. A blank line ends a paragraph. A command not read is kept as it is written, so nothing said is lost.
//! Reading never fails.
//!
//! A page is read in four steps: its includes said in place, what the book knows gathered, that written in, and the
//! text read into blocks (`book`, then `read`); the blocks are set by `setter`.

mod bib;
mod book;
pub mod evaluated;
mod latex;
pub mod said;
pub mod setter;

#[cfg(test)]
pub use book::{whole, written};
pub use latex::inline;
pub use setter::{ABSTRACT, set};

use std::path::Path;

use crate::read::ink::Picture;
use crate::read::page::{Run, Style};
use latex::{command, ended, group, paragraphs, unmarked};
use said::{Answer, Part, Session};

/// What a page says, a block at a time.
#[derive(Clone, PartialEq, Debug)]
pub enum Block {
    Title {
        title: Vec<Run>,
        subtitle: Vec<Run>,
        author: Vec<Run>,
        date: Vec<Run>,
    },
    Abstract(Vec<Vec<Run>>),
    /// A quotation: its paragraphs, and its source.
    Quote {
        paragraphs: Vec<Vec<Run>>,
        source: Option<Vec<Run>>,
    },
    /// The chapters, their sections and subsections, as the page says them: each heading's level, number and runs.
    Contents(Vec<(usize, String, Vec<Run>)>),
    /// A heading: a chapter (level 0), a section (1), a subsection (2) or a paragraph's (3), and its number (none,
    /// unnumbered).
    Heading {
        level: usize,
        number: String,
        runs: Vec<Run>,
    },
    Paragraph(Vec<Run>),
    /// A formula displayed, as written.
    Display(String),
    /// Items: each its marker, its depth, and its runs.
    List(Vec<(String, usize, Vec<Run>)>),
    /// A lemma, a theorem, a definition, an exercise: its name, its number, and what it says.
    Claim {
        name: String,
        number: String,
        runs: Vec<Run>,
    },
    /// Lines kept as written.
    Verbatim(Vec<String>),
    /// A table: how each column's cells are set, and its rows, each its cells' runs, or a rule across.
    Table {
        columns: Vec<char>,
        rows: Vec<Option<Vec<Vec<Run>>>>,
    },
    /// Bangscript said on the page: the library it provides, if it does, and its parts.
    Bang {
        provides: Option<String>,
        parts: Vec<Part>,
    },
    /// A figure: its number (none, unnumbered), the picture its bangscript drew or why it could not, its caption.
    Figure {
        number: String,
        picture: Result<Picture, String>,
        caption: Vec<Run>,
    },
    /// A section's notes, under a short rule: each its number and its text, set smaller than the text.
    Notes(Vec<(String, Vec<Run>)>),
    /// The works cited: each its label ("[3]"), its entry, and whether it has none (a key cited, with no entry).
    Bibliography(Vec<(String, Vec<Run>, bool)>),
    /// A rule across the text.
    Rule,
}

/// The headings, by level: a chapter, a section, a subsection, and a paragraph's, which has no number.
pub const HEADINGS: [&str; 4] = ["chapter", "section", "subsection", "paragraph"];

/// What a form counts as, where the book numbers it: a heading, by its level; or what a chapter counts apart, claims
/// (lemmas, theorems and definitions together), exercises, and figures.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Counted {
    Chapter,
    Section,
    Subsection,
    Claim,
    Exercise,
    Figure,
}

/// Every form a page may say, a heading (`\chapter{…}`) or an environment (`\begin{…}`), and what it counts as, where
/// the book numbers it. The one place that is decided: the book numbers by it (`book`), and the reader takes a number
/// by it; an environment not here is kept as it is written.
pub(super) const FORMS: [(&str, Option<Counted>); 16] = [
    ("chapter", Some(Counted::Chapter)),
    ("section", Some(Counted::Section)),
    ("subsection", Some(Counted::Subsection)),
    ("lemma", Some(Counted::Claim)),
    ("theorem", Some(Counted::Claim)),
    ("definition", Some(Counted::Claim)),
    ("exercise", Some(Counted::Exercise)),
    ("figure", Some(Counted::Figure)),
    ("abstract", None),
    ("quote", None),
    ("verbatim", None),
    ("bang", None),
    ("itemize", None),
    ("enumerate", None),
    ("tabular", None),
    ("thebibliography", None),
];

/// What a form, said with this body, counts as, if the book numbers it: a figure only where its caption says
/// something (a title page's says nothing, and has no number).
pub fn counts(form: &str, body: &str) -> Option<Counted> {
    let counted = FORMS.iter().find(|(name, _)| *name == form)?.1?;
    (counted != Counted::Figure || !captioned(body).0.trim().is_empty()).then_some(counted)
}

/// A figure's caption, and its body with the caption taken out.
pub(super) fn captioned(body: &str) -> (String, String) {
    let Some(at) = body.find("\\caption") else { return (String::new(), body.to_string()) };
    let chars: Vec<char> = body[at + "\\caption".len()..].chars().collect();
    let (caption, past) = group(&chars, 0).unwrap_or_default();
    (caption, format!("{}{}", &body[..at], chars[past.min(chars.len())..].iter().collect::<String>()))
}

/// A page read into blocks, as the file at `path` (where its includes and its book are found from).
pub fn read(path: &Path, text: &str) -> Vec<Block> {
    let (text, book, first) = book::whole(path, text);
    let mut reader = Reader { numbers: book.numbers[first.min(book.numbers.len())..].iter(), cited: &book.cited, ..Reader::default() };
    reader.text(&book::written(&text, &book));
    // The contents are the headings the page goes on to say: its chapters and their sections.
    let headings: Vec<(usize, String, Vec<Run>)> = reader
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Heading { level, number, runs } if *level <= 2 => Some((*level, number.clone(), runs.clone())),
            _ => None,
        })
        .collect();
    for block in &mut reader.blocks {
        if let Block::Contents(contents) = block {
            *contents = headings.clone();
        }
    }
    reader.blocks
}

/// A text being read: the blocks so far, the paragraph being gathered, the title's parts as said, the page's
/// bangscript session, and the book's numbers (each numbered thing takes the next) and citations.
#[derive(Default)]
struct Reader<'b> {
    blocks: Vec<Block>,
    paragraph: String,
    title: [String; 4],
    session: Session,
    numbers: std::slice::Iter<'b, String>,
    cited: &'b [String],
    /// The notes said since the section began, each its number and its text; and how many the chapter has said.
    notes: Vec<(String, Vec<Run>)>,
    noted: usize,
}

impl Reader<'_> {
    /// The paragraph gathered so far, ended.
    fn end_paragraph(&mut self) {
        if !self.paragraph.trim().is_empty() {
            self.blocks.push(Block::Paragraph(inline(self.paragraph.trim())));
        }
        self.paragraph.clear();
    }

    /// A form's number: the book's next, where the book numbers it (`counts`); else none.
    fn number(&mut self, form: &str, body: &str) -> String {
        match counts(form, body) {
            Some(_) => self.numbers.next().cloned().unwrap_or_else(|| "??".into()),
            None => String::new(),
        }
    }

    fn push(&mut self, block: Block) {
        self.end_paragraph();
        self.blocks.push(block);
    }

    /// The notes said since the section began, set as LaTeX sets them, under a short rule, each after its number; and
    /// none waiting.
    fn end_notes(&mut self) {
        self.end_paragraph();
        if !self.notes.is_empty() {
            self.blocks.push(Block::Notes(std::mem::take(&mut self.notes)));
        }
    }

    /// A text read: remarks, blank lines, formulas displayed and commands; all else gathered into paragraphs.
    fn text(&mut self, text: &str) {
        let chars: Vec<char> = text.chars().collect();
        let mut k = 0;
        while k < chars.len() {
            let escaped = chars[..k].iter().rev().take_while(|&&b| b == '\\').count() % 2 == 1;
            k = match chars[k] {
                '%' if !escaped => self.remark(&chars, k),
                '\n' => self.newline(&chars, k),
                '\\' if chars.get(k + 1) == Some(&'[') => self.display(&chars, k),
                '\\' if chars.get(k + 1).is_some_and(|n| n.is_ascii_alphabetic()) => self.command(&chars, k),
                c => {
                    self.paragraph.push(c);
                    k + 1
                }
            };
        }
        self.end_notes();
    }

    /// A remark, to the end of its line: a `% bang:` line done to the session, and said where it cannot be.
    fn remark(&mut self, chars: &[char], k: usize) -> usize {
        let end = (k..chars.len()).find(|&j| chars[j] == '\n').unwrap_or(chars.len());
        let remark: String = chars[k..end].iter().collect();
        if let Some(said) = remark.trim_start_matches('%').trim().strip_prefix("bang:")
            && let Err(why) = self.session.line(said)
        {
            let written = said::Written::Remark(remark.trim().into());
            self.push(Block::Bang { provides: None, parts: vec![Part { written, answer: Some(Answer::Refused(why)) }] });
        }
        end
    }

    /// A line ended: a blank line after it ends the paragraph; else it is a space in it.
    fn newline(&mut self, chars: &[char], k: usize) -> usize {
        let next = (k + 1..chars.len()).find(|&j| !chars[j].is_whitespace() || chars[j] == '\n').unwrap_or(chars.len());
        if chars.get(next) == Some(&'\n') {
            self.end_paragraph();
            return next + 1;
        }
        self.paragraph.push(' ');
        k + 1
    }

    /// A formula displayed, `\[ … \]`; or, never closed, the signs as they are.
    fn display(&mut self, chars: &[char], k: usize) -> usize {
        match (k + 2..chars.len().saturating_sub(1)).find(|&j| chars[j] == '\\' && chars[j + 1] == ']') {
            Some(close) => {
                self.push(Block::Display(chars[k + 2..close].iter().collect()));
                close + 2
            }
            None => {
                self.paragraph.push('\\');
                k + 1
            }
        }
    }

    /// A command: what it says done, and where reading goes on; a command not read, kept in the paragraph as written.
    fn command(&mut self, chars: &[char], k: usize) -> usize {
        let (name, end) = command(chars, k);
        let said = group(chars, end);
        let part = ["title", "subtitle", "author", "date"].iter().position(|part| *part == name);
        match (name.as_str(), said) {
            (_, Some((text, after))) if part.is_some() => {
                self.title[part.expect("a part of the title")] = unmarked(&text);
                after
            }
            ("maketitle", _) => {
                let [title, subtitle, author, date] = self.title.clone().map(|part| inline(&part));
                self.push(Block::Title { title, subtitle, author, date });
                end
            }
            ("chapter" | "section" | "subsection" | "paragraph", Some((text, after))) => {
                let level = HEADINGS.iter().position(|l| *l == name).expect("a heading");
                // A section's notes are set where it ends; a chapter numbers its own from 1. A paragraph's heading
                // ends no section: it has no number, and the notes go on to the section's end.
                if level < 3 {
                    self.end_notes();
                }
                if level == 0 {
                    self.noted = 0;
                }
                let number = self.number(&name, "");
                self.push(Block::Heading { level, number, runs: inline(&unmarked(&text)) });
                after
            }
            ("begin", Some((env, after))) if FORMS.iter().any(|(form, _)| *form == env) => {
                let (close, past) = ended(chars, &env, after);
                self.end_paragraph();
                self.environment(&env, &chars[after..close].iter().collect::<String>());
                past
            }
            ("footnote", Some((text, after))) => {
                self.noted += 1;
                self.paragraph += &format!("${{}}^{{{}}}$", self.noted);
                self.notes.push((self.noted.to_string(), inline(text.trim())));
                after
            }
            ("tableofcontents", _) => {
                self.push(Block::Contents(Vec::new()));
                end
            }
            // An included page's bangscript is said in a scope of its own (`book`); `\appendix` numbers, in `book`.
            ("page", Some((_, after))) => {
                self.end_notes();
                self.session = Session::default();
                after
            }
            ("appendix", _) => end,
            _ => {
                self.paragraph.extend(&chars[k..end]);
                end
            }
        }
    }

    /// An environment read from its body.
    fn environment(&mut self, env: &str, body: &str) {
        let block = match env {
            "abstract" => Block::Abstract(paragraphs(body)),
            "quote" => {
                let mut paragraphs = paragraphs(body);
                let source = paragraphs.pop_if(|last| last.first().is_some_and(|run| run.text.starts_with('—')));
                Block::Quote { paragraphs, source }
            }
            "verbatim" => {
                let body = body.strip_prefix('\n').unwrap_or(body).trim_end_matches([' ', '\n']);
                Block::Verbatim(body.lines().map(String::from).collect())
            }
            "bang" => {
                // `[provides name]` after the environment's name: the library its forms are said in.
                let (provides, body) = match body.strip_prefix('[').and_then(|rest| rest.split_once(']')) {
                    Some((option, rest)) => (option.trim().strip_prefix("provides").map(|name| name.trim().to_string()), rest),
                    None => (None, body),
                };
                Block::Bang { provides, parts: said::said(body, &mut self.session) }
            }
            "figure" => self.figure(body),
            "itemize" | "enumerate" => {
                let items = body.split("\\item").skip(1).map(|item| inline(item.trim()));
                let marker = |k: usize| if env == "enumerate" { format!("{}.", k + 1) } else { "•".into() };
                Block::List(items.enumerate().map(|(k, runs)| (marker(k), 0, runs)).collect())
            }
            "tabular" => table(body),
            "thebibliography" => {
                self.end_notes();
                self.bibliography(body)
            }
            claim => {
                let name = format!("{}{}", claim[..1].to_uppercase(), &claim[1..]);
                Block::Claim { name, number: self.number(claim, body), runs: inline(body.trim()) }
            }
        };
        self.blocks.push(block);
    }

    /// A figure: its caption, and its bangscript, the picture the last form that drew one drew; numbered where it has
    /// a caption.
    fn figure(&mut self, body: &str) -> Block {
        let (caption, code) = captioned(body);
        let parts = said::said(&code, &mut self.session);
        let drawn = parts.iter().rev().find_map(|part| match &part.answer {
            Some(Answer::Drawn(picture)) => Some(Ok(picture.clone())),
            Some(Answer::Refused(why)) => Some(Err(why.clone())),
            _ => None,
        });
        let number = self.number("figure", body);
        Block::Figure {
            number,
            picture: drawn.unwrap_or_else(|| Err("a figure's bangscript draws no picture".into())),
            caption: inline(caption.trim()),
        }
    }

    /// LaTeX's list of the works cited, under "References": each work labelled by its number, a work cited with no
    /// entry said as one.
    fn bibliography(&mut self, body: &str) -> Block {
        // Its widest label, LaTeX's, is passed over.
        let mut works: Vec<(usize, Vec<Run>, bool)> = Vec::new();
        for item in body.split("\\bibitem").skip(1) {
            let chars: Vec<char> = item.chars().collect();
            let Some((key, after)) = group(&chars, 0) else { continue };
            let number = self.cited.iter().position(|k| *k == key.trim()).map_or(self.cited.len() + works.len() + 1, |p| p + 1);
            works.push((number, inline(chars[after..].iter().collect::<String>().trim()), false));
        }
        for (p, key) in self.cited.iter().enumerate() {
            if !body.contains(&format!("\\bibitem{{{key}}}")) {
                let said = format!("{key}: cited, with no entry in the bibliography");
                works.push((p + 1, vec![Run { text: said, style: Style::Plain }], true));
            }
        }
        works.sort_by_key(|(number, ..)| *number);
        self.blocks.push(Block::Heading {
            level: 0,
            number: String::new(),
            runs: vec![Run { text: "References".into(), style: Style::Plain }],
        });
        Block::Bibliography(works.into_iter().map(|(n, runs, missing)| (format!("[{n}]"), runs, missing)).collect())
    }
}

/// A table's body: its columns' letters in a group first, then rows ended by `\\`, cells split by `&` (but `\&`),
/// and `\hline` a rule across wherever it stands between rows.
fn table(body: &str) -> Block {
    let chars: Vec<char> = body.trim_start().chars().collect();
    let (columns, from) = group(&chars, 0).unwrap_or_default();
    let columns: Vec<char> = columns.chars().filter(|c| "lrc".contains(*c)).collect();
    let rest: String = chars[from.min(chars.len())..].iter().collect();
    let mut rows = Vec::new();
    for row in rest.split("\\\\") {
        let mut row = row.trim();
        while let Some(after) = row.strip_prefix("\\hline") {
            rows.push(None);
            row = after.trim_start();
        }
        if row.is_empty() {
            continue;
        }
        let mut cells = vec![String::new()];
        let mut escaped = false;
        for c in row.chars() {
            match c {
                '&' if !escaped => cells.push(String::new()),
                c => cells.last_mut().expect("a cell").push(c),
            }
            escaped = c == '\\' && !escaped;
        }
        rows.push(Some(cells.iter().map(|cell| inline(cell.trim())).collect()));
    }
    Block::Table { columns, rows }
}
