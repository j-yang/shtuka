//! Format → `tate::TreeNode` conversion, the on-ramp that lets shtuka's version
//! history ride on tate's patch/change algebra.
//!
//! Each format engine already computes an *aligned* diff (a [`grid::GridDiff`],
//! a line op stream, …). From that aligned result we reconstruct the two source
//! sides as [`TreeNode`] trees — a stable identity per row/line so tate matches
//! them positionally-but-keyed rather than re-diffing from scratch. Feeding both
//! trees to [`tate::patch::diff`] then yields a *lossless* [`tate::patch::Patch`]
//! (round-trippable, invertible, composable), which we wrap in a
//! [`tate::change::ChangeSet`] for the snapshot manifest.
//!
//! tate stays a pure tree algebra: the alignment (the hard, format-specific
//! part) lives here in shtuka; tate only receives the finished trees.

use tate::tree::TreeNode;

use crate::grid::{GridDiff, Status};
use crate::inline::{Op, OpType};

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
/// exactly, but as a lossless tate patch.
pub fn grid_to_trees(sheet_name: &str, grid: &GridDiff) -> TreePair {
    let col_name = |ci: usize| -> String {
        grid.columns
            .get(ci)
            .map(|c| c.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| format!("col{ci}"))
    };

    let mut a = TreeNode::new("sheet").with_identity(sheet_name).with_label(sheet_name);
    let mut b = TreeNode::new("sheet").with_identity(sheet_name).with_label(sheet_name);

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

#[cfg(test)]
mod tests {
    use super::*;
    use tate::patch::{apply, diff};

    #[test]
    fn grid_pair_roundtrips_through_patch() {
        // A tiny 2-col grid: one equal row, one modified cell, one added row.
        let grid = GridDiff {
            columns: vec![
                crate::grid::GridColumn { name: "VAR".into(), status: Status::Equal },
                crate::grid::GridColumn { name: "LABEL".into(), status: Status::Equal },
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
}
