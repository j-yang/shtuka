//! Format → `tate::TreeNode` conversion, the on-ramp that lets shtuka's version
//! history ride on the tree patch/change algebra.
//!
//! Each format engine already computes an *aligned* diff (a [`grid::GridDiff`],
//! a line op stream, …). From that aligned result we reconstruct the two source
//! sides as [`TreeNode`] trees — a stable identity per row/line so the diff matches
//! them positionally-but-keyed rather than re-diffing from scratch. Feeding both
//! trees to [`tate::patch::diff`] then yields a *lossless* [`tate::patch::Patch`]
//! (round-trippable, invertible, composable), which we wrap in a
//! [`tate::change::ChangeSet`] for the snapshot manifest.
//!
//! the tree algebra stays pure: the alignment (the hard, format-specific
//! part) lives here; the algebra only receives the finished trees.

use tate::tree::TreeNode;

use crate::docx::{Block, DocxResult};
use crate::grid::{GridDiff, Status};
use crate::inline::{Op, OpType};
use crate::pptx::PptxResult;
use crate::rtf::RtfResult;

/// A reconstructed A/B tree pair, ready for `tate::patch::diff(&a, &b)`.
pub struct TreePair {
    pub a: TreeNode,
    pub b: TreeNode,
}

/// Reconstruct the two sides of a spreadsheet from an aligned [`GridDiff`].
///
/// The tree is `sheet → row* → (cells as attributes)`. Each row's identity is
/// its aligned position in the diff (so row *i* on side A matches row *i* on
/// side B — the alignment the grid engine already found), and each cell becomes
/// an attribute keyed by its column name. A row absent on one side contributes
/// no node there, so tate sees it as an add/remove; a modified cell differs in
/// its attribute value, so tate sees a modify. This reproduces the grid diff
/// exactly, but as a lossless patch.
pub fn grid_to_trees(sheet_name: &str, grid: &GridDiff) -> TreePair {
    let col_name = |ci: usize| -> String {
        grid.columns
            .get(ci)
            .map(|c| c.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| format!("col{ci}"))
    };

    let mut a = TreeNode::new("sheet")
        .with_identity(sheet_name)
        .with_label(sheet_name);
    let mut b = TreeNode::new("sheet")
        .with_identity(sheet_name)
        .with_label(sheet_name);

    for (ri, row) in grid.rows.iter().enumerate() {
        // Skip rows unchanged on both sides? No — keep them, so the tree is the
        // full document and the patch is complete (equal rows produce no edit).
        let key = format!("r{ri}");

        // Build each side's row node from the cell's old/new text. A cell is
        // present on side A when it has an `old` value or the row exists there;
        // to keep it simple and faithful we include a cell attribute whenever the
        // corresponding side's text is non-empty OR the row is present on that side.
        let a_present = row.status != Status::Added;
        let b_present = row.status != Status::Removed;

        let mut a_row = TreeNode::new("row").with_identity(&key);
        let mut b_row = TreeNode::new("row").with_identity(&key);
        for (ci, cell) in row.cells.iter().enumerate() {
            let name = col_name(ci);
            if a_present && !cell.old.is_empty() {
                a_row = a_row.with_attr(&name, &cell.old);
            }
            if b_present && !cell.new.is_empty() {
                b_row = b_row.with_attr(&name, &cell.new);
            }
        }
        if a_present {
            a = a.with_child(a_row);
        }
        if b_present {
            b = b.with_child(b_row);
        }
    }

    TreePair { a, b }
}

/// Reconstruct the two sides of a line-based document (text / PDF) from an
/// aligned op stream. The tree is `document → line*`, each line a leaf whose
/// `text` is the line content and whose identity is its aligned index, so
/// equal/replace lines match up and insert/delete lines appear on one side only.
pub fn lines_to_trees(ops: &[Op]) -> TreePair {
    let mut a = TreeNode::new("document");
    let mut b = TreeNode::new("document");
    for (i, op) in ops.iter().enumerate() {
        let key = format!("l{i}");
        match op.typ {
            OpType::Equal | OpType::Replace => {
                a = a.with_child(TreeNode::new("line").with_identity(&key).with_text(&op.old));
                b = b.with_child(TreeNode::new("line").with_identity(&key).with_text(&op.new));
            }
            OpType::Delete => {
                a = a.with_child(TreeNode::new("line").with_identity(&key).with_text(&op.old));
            }
            OpType::Insert => {
                b = b.with_child(TreeNode::new("line").with_identity(&key).with_text(&op.new));
            }
        }
    }
    TreePair { a, b }
}

/// Reconstruct the two sides of a Word document from its aligned block diff.
/// The tree is `document → block*`, each block identified by its aligned row
/// index so equal/modified blocks pair up and added/removed blocks appear on one
/// side only. A block's payload is captured as node text/attrs: a paragraph's
/// text, a table's flattened cells, an image's content hash — enough for a
/// lossless patch that records exactly what changed.
pub fn docx_to_trees(res: &DocxResult) -> TreePair {
    let mut a = TreeNode::new("document");
    let mut b = TreeNode::new("document");
    for (i, row) in res.rows.iter().enumerate() {
        let key = format!("b{i}");
        if let Some(block) = &row.a {
            a = a.with_child(block_to_node(&key, block));
        }
        if let Some(block) = &row.b {
            b = b.with_child(block_to_node(&key, block));
        }
    }
    TreePair { a, b }
}

fn block_to_node(key: &str, block: &Block) -> TreeNode {
    match block {
        Block::Paragraph { text, heading, .. } => {
            let mut n = TreeNode::new("p").with_identity(key).with_text(text);
            if *heading > 0 {
                n = n.with_attr("heading", heading.to_string());
            }
            n
        }
        Block::Table { rows } => {
            let flat = rows
                .iter()
                .map(|r| r.join("\t"))
                .collect::<Vec<_>>()
                .join("\n");
            TreeNode::new("table").with_identity(key).with_text(flat)
        }
        Block::Image { hash, .. } => {
            // The content hash is the diff key: a swapped image changes it.
            TreeNode::new("image")
                .with_identity(key)
                .with_attr("hash", hash)
        }
    }
}

/// Reconstruct the two sides of a PowerPoint deck from its aligned slide diff.
/// The tree is `deck → slide*`, each slide identified by its aligned index, its
/// text the joined content of that side's ops (old for A, new for B).
pub fn pptx_to_trees(res: &PptxResult) -> TreePair {
    let mut a = TreeNode::new("deck");
    let mut b = TreeNode::new("deck");
    for (i, slide) in res.slides.iter().enumerate() {
        let key = format!("s{i}");
        // Rebuild each side's slide text from the op stream: A keeps old lines,
        // B keeps new lines. equal/replace contribute to both; delete to A only,
        // insert to B only.
        let mut a_lines: Vec<&str> = Vec::new();
        let mut b_lines: Vec<&str> = Vec::new();
        for op in &slide.ops {
            match op.typ {
                OpType::Equal | OpType::Replace => {
                    a_lines.push(&op.old);
                    b_lines.push(&op.new);
                }
                OpType::Delete => a_lines.push(&op.old),
                OpType::Insert => b_lines.push(&op.new),
            }
        }
        // A slide present on a side gets a node; status tells us which sides.
        let a_present = slide.status != "added";
        let b_present = slide.status != "removed";
        if a_present {
            a = a.with_child(
                TreeNode::new("slide")
                    .with_identity(&key)
                    .with_text(a_lines.join("\n")),
            );
        }
        if b_present {
            b = b.with_child(
                TreeNode::new("slide")
                    .with_identity(&key)
                    .with_text(b_lines.join("\n")),
            );
        }
    }
    TreePair { a, b }
}

/// Reconstruct the two sides of an RTF table (SAS TLF output) from its aligned
/// row/cell diff. The tree is `table → row* → (cells as attributes)`: each row
/// keyed by aligned index, each cell keyed by its column index carrying that
/// side's text. Mirrors the spreadsheet mapping — a modified cell differs in an
/// attribute value, an added/removed row appears on one side only.
pub fn rtf_to_trees(res: &RtfResult) -> TreePair {
    let mut a = TreeNode::new("table");
    let mut b = TreeNode::new("table");
    for (ri, row) in res.rows.iter().enumerate() {
        let key = format!("r{ri}");
        let a_present = row.status != "added";
        let b_present = row.status != "removed";
        let mut a_row = TreeNode::new("row").with_identity(&key);
        let mut b_row = TreeNode::new("row").with_identity(&key);
        for (ci, cell) in row.cells.iter().enumerate() {
            let col = format!("c{ci}");
            if a_present {
                if let Some(c) = &cell.a {
                    if !c.text.is_empty() {
                        a_row = a_row.with_attr(&col, &c.text);
                    }
                }
            }
            if b_present {
                if let Some(c) = &cell.b {
                    if !c.text.is_empty() {
                        b_row = b_row.with_attr(&col, &c.text);
                    }
                }
            }
        }
        if a_present {
            a = a.with_child(a_row);
        }
        if b_present {
            b = b.with_child(b_row);
        }
    }
    TreePair { a, b }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tate::patch::{apply, diff};

    #[test]
    fn grid_pair_roundtrips_through_patch() {
        // A tiny 2-col grid: one equal row, one modified cell, one added row.
        let grid = GridDiff {
            columns: vec![
                crate::grid::GridColumn {
                    name: "VAR".into(),
                    status: Status::Equal,
                },
                crate::grid::GridColumn {
                    name: "LABEL".into(),
                    status: Status::Equal,
                },
            ],
            rows: vec![
                crate::grid::GridRow {
                    status: Status::Equal,
                    row_a: 1,
                    row_b: 1,
                    header: false,
                    cells: vec![
                        cell(Status::Equal, "AGE", "AGE"),
                        cell(Status::Equal, "Age", "Age"),
                    ],
                },
                crate::grid::GridRow {
                    status: Status::Modified,
                    row_a: 2,
                    row_b: 2,
                    header: false,
                    cells: vec![
                        cell(Status::Equal, "SEX", "SEX"),
                        cell(Status::Modified, "Sex", "Gender"),
                    ],
                },
                crate::grid::GridRow {
                    status: Status::Added,
                    row_a: 0,
                    row_b: 3,
                    header: false,
                    cells: vec![
                        cell(Status::Added, "", "RACE"),
                        cell(Status::Added, "", "Race"),
                    ],
                },
            ],
            ..Default::default()
        };
        let TreePair { a, b } = grid_to_trees("DM", &grid);
        // The lossless patch must turn A back into B exactly.
        let p = diff(&a, &b);
        assert_eq!(apply(&p, &a).unwrap(), b);
    }

    #[test]
    fn lines_pair_roundtrips_through_patch() {
        let ops = vec![
            Op::equal(0, 0, "keep", "keep"),
            Op::replace(1, 1, "old line", "new line", vec![], vec![]),
            Op::delete(2, "gone"),
            Op::insert(3, "added"),
        ];
        let TreePair { a, b } = lines_to_trees(&ops);
        let p = diff(&a, &b);
        assert_eq!(apply(&p, &a).unwrap(), b);
    }

    fn cell(status: Status, old: &str, new: &str) -> crate::grid::CellChange {
        crate::grid::CellChange {
            status,
            old: old.into(),
            new: new.into(),
            old_segs: vec![],
            new_segs: vec![],
        }
    }

    #[test]
    fn docx_pair_roundtrips_through_patch() {
        use crate::docx::{Block, DocxResult, DocxRow};
        let para = |t: &str| Block::Paragraph {
            runs: vec![],
            text: t.into(),
            align: String::new(),
            heading: 0,
        };
        let res = DocxResult {
            rows: vec![
                DocxRow {
                    status: "equal".into(),
                    a: Some(para("Intro")),
                    b: Some(para("Intro")),
                    a_segs: vec![],
                    b_segs: vec![],
                },
                DocxRow {
                    status: "modified".into(),
                    a: Some(para("old body")),
                    b: Some(para("new body")),
                    a_segs: vec![],
                    b_segs: vec![],
                },
                DocxRow {
                    status: "added".into(),
                    a: None,
                    b: Some(Block::Image {
                        data_url: "d".into(),
                        hash: "abc".into(),
                        w: 0,
                        h: 0,
                    }),
                    a_segs: vec![],
                    b_segs: vec![],
                },
                DocxRow {
                    status: "removed".into(),
                    a: Some(Block::Table {
                        rows: vec![vec!["x".into()]],
                    }),
                    b: None,
                    a_segs: vec![],
                    b_segs: vec![],
                },
            ],
            ..Default::default()
        };
        let TreePair { a, b } = docx_to_trees(&res);
        let p = diff(&a, &b);
        assert_eq!(apply(&p, &a).unwrap(), b);
    }

    #[test]
    fn rtf_pair_roundtrips_through_patch() {
        use crate::rtf::{Cell, DiffCell, DiffRow, RtfResult};
        let cell = |st: &str, a: Option<&str>, b: Option<&str>| DiffCell {
            status: st.into(),
            a: a.map(|t| Cell {
                text: t.into(),
                style: Default::default(),
            }),
            b: b.map(|t| Cell {
                text: t.into(),
                style: Default::default(),
            }),
            a_segs: vec![],
            b_segs: vec![],
        };
        let res = RtfResult {
            rows: vec![
                DiffRow {
                    status: "equal".into(),
                    region: "body".into(),
                    cells: vec![
                        cell("equal", Some("Age"), Some("Age")),
                        cell("equal", Some("52"), Some("52")),
                    ],
                },
                DiffRow {
                    status: "modified".into(),
                    region: "body".into(),
                    cells: vec![
                        cell("equal", Some("Sex"), Some("Sex")),
                        cell("modified", Some("M"), Some("F")),
                    ],
                },
                DiffRow {
                    status: "added".into(),
                    region: "body".into(),
                    cells: vec![
                        cell("added", None, Some("Race")),
                        cell("added", None, Some("White")),
                    ],
                },
            ],
            ..Default::default()
        };
        let TreePair { a, b } = rtf_to_trees(&res);
        let p = diff(&a, &b);
        assert_eq!(apply(&p, &a).unwrap(), b);
    }

    #[test]
    fn pptx_pair_roundtrips_through_patch() {
        use crate::pptx::{PptxResult, SlideDiff};
        let res = PptxResult {
            slides: vec![
                SlideDiff {
                    status: "equal".into(),
                    slide_a: 1,
                    slide_b: 1,
                    ops: vec![Op::equal(0, 0, "Title", "Title")],
                },
                SlideDiff {
                    status: "modified".into(),
                    slide_a: 2,
                    slide_b: 2,
                    ops: vec![Op::replace(0, 0, "old", "new", vec![], vec![])],
                },
                SlideDiff {
                    status: "added".into(),
                    slide_a: 0,
                    slide_b: 3,
                    ops: vec![Op::insert(0, "brand new slide")],
                },
            ],
            ..Default::default()
        };
        let TreePair { a, b } = pptx_to_trees(&res);
        let p = diff(&a, &b);
        assert_eq!(apply(&p, &a).unwrap(), b);
    }
}
