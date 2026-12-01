//! Reading's tests: two batteries, over what there is to read. Every markdown file of the tree, and a few odd texts,
//! is set with nothing it says lost; and the book reads whole, which holds the book to the code as either is changed.
//!
//! The rest is seen where it is read, and by better eyes than a test's: a glyph missing, an atlas laid wrong, a table,
//! a quotation or a footnote set wrong, a picture in ink, the index's tree, a line said in the REPL. The window's page
//! is held to the page drawn here (`--window-check`). And what holds by construction is held by no test: a file is
//! read only under the working directory (`permitted`); a page's recipe is one of the generators a page may name, or
//! is not run (`recipe::Recipe`); a kept line is its rows; nothing in the reader is random.

use std::path::Path;

use super::bangex::Block;
use super::bangex::said::{Answer, Written};
use super::font::Faces;
use super::markdown::read;
use super::page::{Row, Run};
use super::{POINTS, opened};

/// Rows said back, each a line of text.
fn lines(rows: &[Row]) -> Vec<String> {
    rows.iter().map(|r| r.cells.iter().map(|&(c, _)| c).collect()).collect()
}

/// Texts that try the reader's edges.
const ODD: &[&str] = &[
    "",
    "\n\n\n",
    "```\nan unclosed fence\n",
    "**an unclosed star",
    "# \n#\n####### seven is not a heading",
    "- \n-\n1.\n1. one\n  - two\n    3) three",
    "| a | b |\n|---|---|\n| 1 | 2 |",
    "> a quote\n>\n> going on",
    "---\n***\n___\n- - -",
    "a word longer than any row: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa end",
    "\ttabs\tand ≤ ² → ∘ · and 日本 and 🙂",
];

/// Every `.md` file of the tree, but those under `references/` and `target/`.
fn markdown_files() -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut open = vec![std::path::PathBuf::from(".")];
    while let Some(dir) = open.pop() {
        for entry in std::fs::read_dir(&dir).expect("the tree reads").flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() && !name.starts_with('.') && name != "references" && name != "target" {
                open.push(path);
            } else if name.ends_with(".md") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// The texts the tests run over: the odd ones and every markdown file of the tree.
fn texts() -> Vec<String> {
    let mut texts: Vec<String> = ODD.iter().map(|t| t.to_string()).collect();
    texts.extend(markdown_files().iter().map(|p| std::fs::read_to_string(p).expect("a markdown file reads")));
    texts
}

/// Setting a markdown page loses nothing it says: what its headings, paragraphs, items and kept lines say comes back
/// in its rows, in order (an item's marker hung in the margin apart).
#[test]
fn setting_loses_nothing_said() {
    let faces = Faces::new();
    let said = |runs: &[Run]| runs.iter().map(|r| r.text.clone()).collect::<String>();
    for text in texts() {
        let blocks = read(&text);
        let expected: String = blocks
            .iter()
            .map(|block| match block {
                Block::Heading { runs, .. } | Block::Paragraph(runs) => said(runs),
                Block::List(items) => items.iter().map(|(_, _, runs)| said(runs)).collect(),
                Block::Verbatim(lines) => lines.concat(),
                _ => String::new(),
            })
            .collect();
        let (rows, _) = super::bangex::set(&blocks, &faces);
        let shown = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        assert_eq!(shown(&lines(&rows).concat()), shown(&expected));
    }
}

/// The book reads whole, and is at one with the code. Every form it says is answered, but those it says in order to
/// show a refusal; every figure is drawn; every work cited has an entry, and every ref a label. What it numbers,
/// read, is what it gathered, every number in order (`FORMS`, said once), and a chapter opened alone is numbered as it
/// is in the book. And drawn again at the window's farthest zoom, 120 points an em, its atlas is within what the
/// window's card takes (`font::MOST` a side).
#[test]
fn the_book_reads_whole() {
    /// The forms the book says to show that they are refused: chapter 1, a filter by a truth of the run; chapter 3,
    /// an `if` by one.
    const MEANT: [&str; 2] = ["(filter (lambda (x) (above x 2)) (range 6))", "(if (above 2 1) 1 2)"];
    let path = Path::new("BOOK.bangex.md");
    let text = opened("BOOK.bangex.md").expect("the book's pages read").1;
    let blocks = super::bangex::read(path, &text);
    let mut refused = Vec::new();
    for block in &blocks {
        match block {
            Block::Bang { parts, .. } => {
                for part in parts {
                    if let (Written::Form(form), Some(Answer::Refused(why))) = (&part.written, &part.answer) {
                        assert!(MEANT.contains(&form.as_str()), "the book says `{form}`, and it is refused: {why}");
                        refused.push(form.as_str());
                    }
                }
            }
            Block::Figure { picture, .. } => assert!(picture.is_ok(), "a figure of the book is not drawn: {:?}", picture.as_ref().err()),
            Block::Bibliography(works) => {
                assert!(!works.is_empty() && works.iter().all(|(_, _, missing)| !missing), "every work cited has an entry");
            }
            _ => {}
        }
    }
    assert_eq!(refused, MEANT, "what the book means to be refused is refused");
    // Numbers, read, are the numbers gathered; and no ref is left without its label.
    let (whole, book, _) = super::bangex::whole(path, &text);
    let numbered = |blocks: &[Block], chapters: bool| -> Vec<String> {
        let number = |block: &Block| match block {
            Block::Heading { level: 0, number, .. } => Some(number.clone()),
            Block::Heading { number, .. } | Block::Claim { number, .. } | Block::Figure { number, .. } if !chapters => Some(number.clone()),
            _ => None,
        };
        blocks.iter().filter_map(number).filter(|number| !number.is_empty()).collect()
    };
    assert!(book.numbers.len() > 50, "the book numbers its chapters, sections, claims and figures");
    assert_eq!(numbered(&blocks, false), book.numbers);
    assert_eq!(super::bangex::written(&whole, &book).matches("??").count(), whole.matches("??").count(), "every ref has its label");
    // Each chapter, opened alone, is numbered as it is in the book.
    let alone: Vec<String> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("\\include{")?.strip_suffix('}'))
        .flat_map(|name| {
            let page = format!("{name}.bangex.md");
            numbered(&super::bangex::read(Path::new(&page), &opened(&page).expect("a chapter reads").1), true)
        })
        .collect();
    assert!(alone.len() >= 10 && alone == numbered(&blocks, true), "{alone:?}");
    // At the farthest zoom the book's atlas fits the card.
    let faces = Faces::new();
    let mut reading = super::Reading::of_file("BOOK.bangex.md", &text, &faces, POINTS);
    reading.at(&faces, 120.0);
    let atlas = &reading.atlas;
    assert!(atlas.width <= super::font::MOST && atlas.height <= super::font::MOST, "{}×{}", atlas.width, atlas.height);
    assert_eq!(atlas.pictures.len(), reading.page.pictures.len());
}
