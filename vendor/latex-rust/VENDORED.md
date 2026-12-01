# latex-rust, vendored

`latex-rust` 3.0.3 (Jeffrey S Carr, MIT OR Apache-2.0, https://github.com/jscarr64/latex-rust), copied here on
2026-11-22 and cropped for wildbang, at maud's asking: LaTeX math laid out in wildbang's own face (Latin Modern
Math), with no font crate but the one wildbang already reads fonts with.

- **Kept as it was:** `src/parser/` (LaTeX math to an AST), `src/layout/` (the TeX box model, exact rationals),
  `src/font/math.rs` (the OpenType MATH table), and the crate's top-level modules (`dim`, `symbols`, `atoms`, ...).
- **Rewritten:** `src/font/mod.rs`'s reading of a face: `skrifa` gave way to `ttf-parser` (metrics, bounds and the
  `ssty` script alternates in GSUB). Bounds are now whole font units.
- **Kept, beside the code:** `data/` (the symbol and colour tables it reads while compiling).
- **Dropped:** `src/render/` (SVG, PNG, egui: wildbang draws the boxes itself), the embedded STIX Two Math face
  (`MathFont::stix_two_math`, `STIX_TWO_MATH_*`), the tests, benches and gold files.

Its licences are kept beside it (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`). It is not wildbang's code nor in its
style: it is held to its own, and left out of wildbang's measures.
