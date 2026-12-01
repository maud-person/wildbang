//! Reading: a markdown file set as a page, to read in the window rather than in an editor.
//!
//! A file is read only if it lies under the working directory, its path followed through every link and `..` first;
//! anything else is refused, said why. Its text is read as blocks: LaTeX, a little of it, where it ends `.bangex.md`
//! (`bangex`), else the little of markdown a page needs (`markdown`). The blocks are set as glyphs of Latin Modern
//! (`bangex::setter`, `font`), and the glyphs drawn from an atlas of just the ones the page uses (`page`). The index
//! and the REPL are rows, laid a cell a character. `--read` says a page's rows back, and the characters set from
//! another face or not at all; with `--picture` it draws the page, the reference the window's page is held to.

pub mod bangex;
pub mod font;
pub mod index;
pub mod ink;
pub mod markdown;
pub mod page;
pub mod recipe;
pub mod repl;
pub mod summary;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use font::{Atlas, Faces};
use page::{Page, Quad};

/// Points of the picture an em of text is drawn at, unless a zoom says otherwise.
pub const POINTS: f32 = 20.0;

/// Dots an em a picture in ink is drawn at (`ink`): the reader's finest resolution, eight times its own size, past
/// the farthest the window zooms, so that a picture is only ever shrunk to be shown. An em of the text is ten of
/// TeX's points, as a LaTeX article's is, so this is about 1,156 dots an inch.
pub const DOTS: f32 = 8.0 * POINTS;

/// A markdown file's path, if it may be read; its text as it is to be read; and where its first line is a recipe,
/// what was done with it (`recipe`).
pub fn opened(path: &str) -> Result<(PathBuf, String, Option<recipe::Made>), String> {
    let found = permitted(path, "md")?;
    let text = std::fs::read_to_string(&found).map_err(|e| format!("{path}: {e}"))?;
    let (text, made) = recipe::fresh(text);
    Ok((found, text, made))
}

/// A path, if it may be read: a file ending so, under the working directory, its links and `..` followed first.
pub fn permitted(path: &str, ending: &str) -> Result<PathBuf, String> {
    let here = std::env::current_dir().and_then(|d| d.canonicalize()).map_err(|e| format!("the working directory: {e}"))?;
    let found = Path::new(path).canonicalize().map_err(|e| format!("{path}: {e}"))?;
    if found.extension().and_then(|e| e.to_str()) != Some(ending) {
        return Err(format!("{path}: only a file ending .{ending} is read"));
    }
    if !found.starts_with(&here) {
        return Err(format!("{path}: only a file under the working directory is read"));
    }
    if !found.is_file() {
        return Err(format!("{path}: not a file"));
    }
    Ok(found)
}

/// Every markdown file under a directory, by its path from there, in order; none under a directory whose name
/// begins with a dot, nor under `target` or `references` (what is built, and the trees kept only to read).
pub fn markdown_files(root: &Path) -> Vec<PathBuf> {
    const MOST: usize = 5000;
    let mut found = Vec::new();
    let mut open = vec![PathBuf::new()];
    while let Some(dir) = open.pop() {
        let Ok(entries) = std::fs::read_dir(root.join(&dir)) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let path = dir.join(&name);
            let kind = entry.file_type();
            if kind.as_ref().is_ok_and(|k| k.is_dir()) {
                if !name.starts_with('.') && name != "target" && name != "references" {
                    open.push(path);
                }
            } else if name.ends_with(".md") && found.len() < MOST {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// A text set as a page, at so many points an em: its rows, the page, the atlas of its glyphs, and its quads.
pub struct Reading {
    pub rows: Vec<page::Row>,
    pub page: Page,
    pub atlas: Atlas,
    pub quads: Vec<Quad>,
    pub points: f32,
}

impl Reading {
    /// A file's text set as a page, as its name says: LaTeX where it ends `.bangex.md`, else markdown.
    pub fn of_file(path: &str, text: &str, faces: &Faces, points: f32) -> Reading {
        match path.ends_with(".bangex.md") {
            true => Reading::of_blocks(&bangex::read(Path::new(path), text), faces, points),
            false => Reading::of(text, faces, points),
        }
    }

    /// A markdown text set as a page.
    pub fn of(text: &str, faces: &Faces, points: f32) -> Reading {
        Reading::of_blocks(&markdown::read(text), faces, points)
    }

    fn of_blocks(blocks: &[bangex::Block], faces: &Faces, points: f32) -> Reading {
        let (rows, page) = bangex::set(blocks, faces);
        Reading::laid(rows, page, faces, points)
    }

    /// Rows laid as a page of rows (the index, the REPL).
    pub fn of_rows(rows: Vec<page::Row>, faces: &Faces, points: f32) -> Reading {
        let page = bangex::setter::rows(&rows, faces);
        Reading::laid(rows, page, faces, points)
    }

    /// A page set, its atlas laid and its quads made at so many points an em.
    fn laid(rows: Vec<page::Row>, page: Page, faces: &Faces, points: f32) -> Reading {
        let atlas = atlas(&page, faces, points);
        let quads = page::quads(&page, &atlas, points);
        Reading { rows, page, atlas, quads, points }
    }

    /// The same page drawn at another size, so many points an em: its glyphs drawn again at that size and its
    /// pictures shrunk again from their dots, so that seen at that zoom it is as sharp as it is at its own. What the
    /// window does when its zoom has settled.
    pub fn at(&mut self, faces: &Faces, points: f32) {
        self.atlas = atlas(&self.page, faces, points);
        self.quads = page::quads(&self.page, &self.atlas, points);
        self.points = points;
    }
}

/// A page's atlas at so many points an em: its glyphs drawn at that size, and its pictures shrunk to it.
fn atlas(page: &Page, faces: &Faces, points: f32) -> Atlas {
    let pictures: Vec<(&ink::Picture, [f32; 2])> = page.pictures.iter().map(|(picture, [_, _, w, h])| (picture, [*w, *h])).collect();
    Atlas::bake(faces, page::keys(page, points)).with_pictures(&pictures, points)
}

/// `--evaluate`: a page written out evaluated (`bangex::evaluated`), beside it, as `EVALUATED-` and its name; said
/// back, where it was written and its contents by line.
pub fn evaluated(path: &str) -> Result<String, String> {
    let (found, text, _) = opened(path)?;
    let name = found.file_name().and_then(|name| name.to_str()).ok_or("a page has a name")?;
    let to = found.with_file_name(format!("EVALUATED-{name}"));
    let (written, red) = bangex::evaluated::evaluated(Path::new(path), &text);
    std::fs::write(&to, &written).map_err(|e| format!("{}: {e}", to.display()))?;
    let contents: String = written
        .lines()
        .skip_while(|line| !line.starts_with("Contents, by line"))
        .take_while(|line| !line.is_empty())
        .map(|line| format!("{line}\n"))
        .collect();
    let red: String = red.iter().map(|line| format!("  {line}\n")).collect();
    Ok(format!("{}: {} lines\n{contents}\nset in red, {}:\n{red}", to.display(), written.lines().count(), red.lines().count()))
}

/// `--read`: a file's rows said back, and what fell back; with a picture, the page drawn.
pub fn told(path: &str, picture: Option<&str>) -> Result<String, String> {
    let (_, text, made) = opened(path)?;
    let faces = Faces::new();
    let reading = Reading::of_file(path, &text, &faces, POINTS);
    let mut told = String::new();
    for row in &reading.rows {
        let cells: String = row.cells.iter().map(|&(c, _)| c).collect();
        told += cells.trim_end();
        told.push('\n');
    }
    let (math, missing) = page::fell_back(&reading.page);
    let list = |set: &std::collections::BTreeMap<char, usize>| set.keys().map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
    told += &format!(
        "\n{} rows, {} glyphs, {} drawn in an atlas of {}×{} points\n",
        reading.rows.len(),
        reading.page.glyphs.len(),
        reading.atlas.glyphs.len(),
        reading.atlas.width,
        reading.atlas.height
    );
    if !math.is_empty() {
        told += &format!("set from Latin Modern Math: {}\n", list(&math));
    }
    if !missing.is_empty() {
        told += &format!("in no face, set as ?: {}\n", list(&missing));
    }
    if let Some(made) = made {
        told += &format!("its recipe: {}\n", made.said());
    }
    if let Some(file) = picture {
        let (width, height, bytes) = page::composite(&reading.page, &reading.quads, &reading.atlas, reading.points);
        crate::picture::write_ppm(file, width, height, &bytes)?;
        told += &format!("drawn to {file}, {width}×{height} points\n");
    }
    Ok(told)
}
