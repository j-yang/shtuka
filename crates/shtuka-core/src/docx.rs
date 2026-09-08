//! Word (.docx) diff, rendered side-by-side like the PDF view.
//!
//! We parse `word/document.xml` into an ordered sequence of BLOCKS — paragraphs
//! (with per-run styling), tables, and inline images — then align the two
//! documents' blocks with an LCS so an inserted block stays a single insert.
//! Paragraphs that changed are paired and word-level highlighted; images diff by
//! content hash (so a swapped screenshot shows as modified, not lost). The
//! frontend renders the aligned blocks in two synced columns.

use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::HashMap;
use std::io::Read;

use crate::inline::{inline_segments, pair_replacements, OpType, Seg, DEFAULT_SIMILARITY};
use crate::lines::diff;
use crate::xml_local_name;

use serde::{Deserialize, Serialize};

/// A styled run of text within a paragraph.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Run {
    pub text: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub underline: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// One document block, in reading order. Exactly one variant per block.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Block {
    /// A paragraph: styled runs plus alignment. `text` is the concatenated plain
    /// text (used for diffing/aligning).
    Paragraph {
        runs: Vec<Run>,
        text: String,
        /// "left" | "center" | "right" | "" (default/left).
        #[serde(default, skip_serializing_if = "String::is_empty")]
        align: String,
        /// Heading level 1..=6 if this paragraph is a heading, else 0.
        #[serde(default, skip_serializing_if = "is_zero")]
        heading: u8,
    },
    /// A table: rows of cells (each cell is plain text).
    Table { rows: Vec<Vec<String>> },
    /// An inline image: base64 data URL + a content hash for diffing.
    Image {
        /// `data:<mime>;base64,...` ready to drop into an <img src>.
        #[serde(rename = "dataUrl")]
        data_url: String,
        /// Hex sha256 of the image bytes — the diff key.
        hash: String,
        /// Rendered width/height hint in pixels (from EMU), 0 if unknown.
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        w: u32,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        h: u32,
    },
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}
fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

/// One aligned row in the side-by-side diff.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocxRow {
    /// "equal" | "added" | "removed" | "modified".
    pub status: String,
    /// Block on the A (old) side, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<Block>,
    /// Block on the B (new) side, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub b: Option<Block>,
    /// For a modified paragraph: word-level segments for each side (only the
    /// changed spans are marked), so the UI highlights precisely.
    #[serde(rename = "aSegs", default, skip_serializing_if = "Vec::is_empty")]
    pub a_segs: Vec<Seg>,
    #[serde(rename = "bSegs", default, skip_serializing_if = "Vec::is_empty")]
    pub b_segs: Vec<Seg>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct DocxResult {
    #[serde(rename = "fileType")]
    pub file_type: String,
    #[serde(rename = "pathA")]
    pub path_a: String,
    #[serde(rename = "pathB")]
    pub path_b: String,
    pub rows: Vec<DocxRow>,
    pub added: usize,
    pub modified: usize,
    pub removed: usize,
}

pub fn docx_diff(path_a: &str, path_b: &str) -> Result<DocxResult, String> {
    let blocks_a = read_docx(path_a).map_err(|e| format!("read A: {e}"))?;
    let blocks_b = read_docx(path_b).map_err(|e| format!("read B: {e}"))?;

    let mut res = DocxResult {
        file_type: "docx".into(),
        path_a: path_a.into(),
        path_b: path_b.into(),
        ..Default::default()
    };

    // Align blocks by a per-block signature so an inserted block is one insert
    // and repeated content doesn't cascade. Signatures make equal blocks compare
    // equal in the LCS; we recover the real Block objects by index afterwards.
    let sig_a: Vec<String> = blocks_a.iter().map(block_sig).collect();
    let sig_b: Vec<String> = blocks_b.iter().map(block_sig).collect();
    let ops = pair_replacements(diff(&sig_a, &sig_b), DEFAULT_SIMILARITY);

    // Op indices are 0-based into the block sequences (see inline/lines).
    for op in &ops {
        match op.typ {
            OpType::Equal => {
                res.rows.push(DocxRow {
                    status: "equal".into(),
                    a: blocks_a.get(op.a).cloned(),
                    b: blocks_b.get(op.b).cloned(),
                    a_segs: Vec::new(),
                    b_segs: Vec::new(),
                });
            }
            OpType::Insert => {
                res.added += 1;
                res.rows.push(DocxRow {
                    status: "added".into(),
                    a: None,
                    b: blocks_b.get(op.b).cloned(),
                    a_segs: Vec::new(),
                    b_segs: Vec::new(),
                });
            }
            OpType::Delete => {
                res.removed += 1;
                res.rows.push(DocxRow {
                    status: "removed".into(),
                    a: blocks_a.get(op.a).cloned(),
                    b: None,
                    a_segs: Vec::new(),
                    b_segs: Vec::new(),
                });
            }
            OpType::Replace => {
                res.modified += 1;
                let a = blocks_a.get(op.a).cloned();
                let b = blocks_b.get(op.b).cloned();
                // Word-level segments only make sense for paragraph↔paragraph.
                let (mut a_segs, mut b_segs) = (Vec::new(), Vec::new());
                if let (
                    Some(Block::Paragraph { text: ta, .. }),
                    Some(Block::Paragraph { text: tb, .. }),
                ) = (&a, &b)
                {
                    if let Some((sa, sb)) = inline_segments(ta, tb, DEFAULT_SIMILARITY) {
                        a_segs = sa;
                        b_segs = sb;
                    }
                }
                res.rows.push(DocxRow {
                    status: "modified".into(),
                    a,
                    b,
                    a_segs,
                    b_segs,
                });
            }
        }
    }

    Ok(res)
}

/// A stable signature for aligning blocks. Paragraphs key on their text, tables
/// on their flattened cells, images on their content hash — so equal blocks
/// match and a modified paragraph (similar text) still pairs via pair_replacements.
fn block_sig(b: &Block) -> String {
    match b {
        Block::Paragraph { text, .. } => format!("P:{text}"),
        Block::Table { rows } => {
            let flat: String = rows
                .iter()
                .map(|r| r.join("\t"))
                .collect::<Vec<_>>()
                .join("\n");
            format!("T:{flat}")
        }
        Block::Image { hash, .. } => format!("I:{hash}"),
    }
}

/// EMU (English Metric Units) per pixel at 96 DPI: 914400 EMU/inch ÷ 96.
const EMU_PER_PX: u32 = 9525;

fn read_docx(path: &str) -> Result<Vec<Block>, String> {
    if path.is_empty() {
        return Ok(Vec::new());
    }
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;

    // Read the main document XML.
    let mut xml = String::new();
    {
        let mut entry = zip
            .by_name("word/document.xml")
            .map_err(|e| format!("word/document.xml: {e}"))?;
        entry.read_to_string(&mut xml).map_err(|e| e.to_string())?;
    }
    // Read the relationship map (rId → media path).
    let mut rels_xml = String::new();
    if let Ok(mut r) = zip.by_name("word/_rels/document.xml.rels") {
        let _ = r.read_to_string(&mut rels_xml);
    }
    let rels = parse_rels(&rels_xml);

    // Pre-load referenced media into data URLs + hashes, so parsing can resolve
    // r:embed ids without re-opening the archive per image.
    let mut media: HashMap<String, (String, String)> = HashMap::new(); // rId → (dataUrl, hash)
    for (rid, target) in &rels {
        let full = normalize_media_path(target);
        if let Ok(mut e) = zip.by_name(&full) {
            let mut bytes = Vec::new();
            if e.read_to_end(&mut bytes).is_ok() && !bytes.is_empty() {
                let mime = mime_for(&full);
                let hash = crate::hex(&sha256(&bytes));
                let b64 = base64_encode(&bytes);
                media.insert(rid.clone(), (format!("data:{mime};base64,{b64}"), hash));
            }
        }
    }

    Ok(parse_document_xml(&xml, &media))
}

/// Parse document.xml into an ordered block list.
fn parse_document_xml(xml: &str, media: &HashMap<String, (String, String)>) -> Vec<Block> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut blocks: Vec<Block> = Vec::new();

    // Table state.
    let mut table_depth = 0i32;
    let mut cur_table_rows: Vec<Vec<String>> = Vec::new();
    let mut cur_row: Vec<String> = Vec::new();
    let mut cur_cell = String::new();

    // Paragraph state.
    let mut cur_runs: Vec<Run> = Vec::new();
    let mut cur_align = String::new();
    let mut cur_heading: u8 = 0;
    // Current run text + style (a <w:r> may hold multiple <w:t>).
    let mut run_text = String::new();
    let mut run_bold = false;
    let mut run_italic = false;
    let mut run_underline = false;
    let mut in_text = false;
    let mut text_buf = String::new();
    let mut in_rpr = false; // inside <w:rPr> (run properties)
    let mut in_ppr = false; // inside <w:pPr> (paragraph properties)
                            // Images collected within the current paragraph (emitted as their own blocks
                            // after the paragraph text, preserving reading order well enough).
    let mut para_images: Vec<Block> = Vec::new();
    // <wp:extent> precedes its <a:blip> in a drawing, so stash the size here and
    // apply it to the next image we push.
    let mut pending_extent: Option<(u32, u32)> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = xml_local_name(e.name().as_ref());
                match name.as_str() {
                    "tbl" => {
                        table_depth += 1;
                        if table_depth == 1 {
                            cur_table_rows.clear();
                        }
                    }
                    "tr" if table_depth > 0 => cur_row.clear(),
                    "tc" if table_depth > 0 => cur_cell.clear(),
                    "pPr" => in_ppr = true,
                    "rPr" => in_rpr = true,
                    "r" => {
                        run_text.clear();
                        run_bold = false;
                        run_italic = false;
                        run_underline = false;
                    }
                    // Run-level toggles live inside <w:rPr>.
                    "b" if in_rpr => run_bold = true,
                    "i" if in_rpr => run_italic = true,
                    "u" if in_rpr => run_underline = true,
                    "t" => {
                        in_text = true;
                        text_buf.clear();
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(e)) => {
                let name = xml_local_name(e.name().as_ref());
                match name.as_str() {
                    "b" if in_rpr => run_bold = true,
                    "i" if in_rpr => run_italic = true,
                    "u" if in_rpr => run_underline = true,
                    // Paragraph alignment: <w:jc w:val="center"/> inside <w:pPr>.
                    "jc" if in_ppr => {
                        if let Some(v) = attr_val(&e, "val") {
                            cur_align = match v.as_str() {
                                "center" => "center".into(),
                                "right" | "end" => "right".into(),
                                "both" | "left" | "start" => String::new(),
                                _ => String::new(),
                            };
                        }
                    }
                    // Heading style: <w:pStyle w:val="Heading1"/> inside <w:pPr>.
                    "pStyle" if in_ppr => {
                        if let Some(v) = attr_val(&e, "val") {
                            cur_heading = heading_level(&v);
                        }
                    }
                    // Image reference: <a:blip r:embed="rId9"/>.
                    "blip" => {
                        if let Some(rid) = attr_val(&e, "embed") {
                            if let Some((data_url, hash)) = media.get(&rid) {
                                let (w, h) = pending_extent.take().unwrap_or((0, 0));
                                para_images.push(Block::Image {
                                    data_url: data_url.clone(),
                                    hash: hash.clone(),
                                    w,
                                    h,
                                });
                            }
                        }
                    }
                    // Image size hint: <wp:extent cx=".." cy=".."/> (EMU). It
                    // precedes the <a:blip>, so stash for the next image.
                    "extent" => {
                        if let (Some(cx), Some(cy)) = (attr_val(&e, "cx"), attr_val(&e, "cy")) {
                            if let (Ok(cx), Ok(cy)) = (cx.parse::<u32>(), cy.parse::<u32>()) {
                                pending_extent = Some((cx / EMU_PER_PX, cy / EMU_PER_PX));
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(t)) => {
                if in_text {
                    text_buf.push_str(&t.unescape().unwrap_or_default());
                }
            }
            Ok(Event::End(e)) => {
                let name = xml_local_name(e.name().as_ref());
                match name.as_str() {
                    "t" if in_text => {
                        run_text.push_str(&text_buf);
                        in_text = false;
                    }
                    "rPr" => in_rpr = false,
                    "pPr" => in_ppr = false,
                    "r" => {
                        if !run_text.is_empty() {
                            if table_depth > 0 {
                                cur_cell.push_str(&run_text);
                            } else {
                                cur_runs.push(Run {
                                    text: std::mem::take(&mut run_text),
                                    bold: run_bold,
                                    italic: run_italic,
                                    underline: run_underline,
                                });
                            }
                        }
                        run_text.clear();
                    }
                    "tc" if table_depth > 0 => {
                        cur_row.push(cur_cell.trim().to_string());
                        cur_cell.clear();
                    }
                    "tr" if table_depth > 0 => {
                        cur_table_rows.push(std::mem::take(&mut cur_row));
                    }
                    "tbl" => {
                        table_depth -= 1;
                        if table_depth == 0 {
                            blocks.push(Block::Table {
                                rows: std::mem::take(&mut cur_table_rows),
                            });
                        }
                    }
                    "p" if table_depth == 0 => {
                        let text: String = cur_runs.iter().map(|r| r.text.as_str()).collect();
                        let text = text.trim().to_string();
                        if !text.is_empty() {
                            blocks.push(Block::Paragraph {
                                runs: std::mem::take(&mut cur_runs),
                                text,
                                align: std::mem::take(&mut cur_align),
                                heading: cur_heading,
                            });
                        } else {
                            cur_runs.clear();
                            cur_align.clear();
                        }
                        cur_heading = 0;
                        // Emit any images gathered in this paragraph as blocks.
                        for img in para_images.drain(..) {
                            blocks.push(img);
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    blocks
}

/// Map a Word heading style id ("Heading2") to a level 1..=6, else 0.
fn heading_level(style: &str) -> u8 {
    let lower = style.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("heading") {
        return rest.trim().parse::<u8>().unwrap_or(0).min(6);
    }
    0
}

/// Extract an attribute value by local name from a start/empty tag.
fn attr_val(e: &quick_xml::events::BytesStart, local: &str) -> Option<String> {
    e.attributes().flatten().find_map(|a| {
        let key = xml_local_name(a.key.as_ref());
        if key == local {
            Some(String::from_utf8_lossy(&a.value).into_owned())
        } else {
            None
        }
    })
}

/// Parse document.xml.rels into a map of relationship id → target path.
fn parse_rels(xml: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) => {
                if xml_local_name(e.name().as_ref()) == "Relationship" {
                    let id = attr_val(&e, "Id");
                    let target = attr_val(&e, "Target");
                    if let (Some(id), Some(target)) = (id, target) {
                        out.insert(id, target);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
    out
}

/// Turn a rels Target ("media/image1.png" or "../media/x.png") into a zip path
/// rooted at "word/".
fn normalize_media_path(target: &str) -> String {
    let t = target.trim_start_matches("./");
    if let Some(rest) = t.strip_prefix("../") {
        rest.to_string()
    } else {
        format!("word/{t}")
    }
}

fn mime_for(path: &str) -> &'static str {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else if lower.ends_with(".bmp") {
        "image/bmp"
    } else if lower.ends_with(".svg") {
        "image/svg+xml"
    } else if lower.ends_with(".emf") {
        "image/emf"
    } else if lower.ends_with(".wmf") {
        "image/wmf"
    } else {
        "application/octet-stream"
    }
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().into()
}

/// Minimal standard base64 encoder (no external dependency).
fn base64_encode(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            T[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paras(blocks: &[Block]) -> Vec<String> {
        blocks
            .iter()
            .filter_map(|b| match b {
                Block::Paragraph { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn parses_paragraphs_runs_and_tables() {
        let xml = r#"<w:document xmlns:w="x"><w:body>
            <w:p><w:r><w:rPr><w:b/></w:rPr><w:t>Hello </w:t></w:r><w:r><w:t>world</w:t></w:r></w:p>
            <w:tbl>
              <w:tr><w:tc><w:p><w:r><w:t>A1</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>B1</w:t></w:r></w:p></w:tc></w:tr>
            </w:tbl>
            </w:body></w:document>"#;
        let blocks = parse_document_xml(xml, &HashMap::new());
        assert_eq!(paras(&blocks), vec!["Hello world"]);
        // First run is bold, second is not.
        if let Block::Paragraph { runs, .. } = &blocks[0] {
            assert!(runs[0].bold);
            assert!(!runs[1].bold);
        } else {
            panic!("expected paragraph");
        }
        assert!(
            matches!(&blocks[1], Block::Table { rows } if rows == &vec![vec!["A1".to_string(), "B1".to_string()]])
        );
    }

    #[test]
    fn insert_paragraph_is_single_added_row() {
        let a = r#"<w:document xmlns:w="x"><w:body>
            <w:p><w:r><w:t>Alpha</w:t></w:r></w:p>
            <w:p><w:r><w:t>Charlie</w:t></w:r></w:p>
            </w:body></w:document>"#;
        let b = r#"<w:document xmlns:w="x"><w:body>
            <w:p><w:r><w:t>Alpha</w:t></w:r></w:p>
            <w:p><w:r><w:t>Beta NEW</w:t></w:r></w:p>
            <w:p><w:r><w:t>Charlie</w:t></w:r></w:p>
            </w:body></w:document>"#;
        // Write to temp docx-like isn't needed; go through parse + align directly.
        let ba = parse_document_xml(a, &HashMap::new());
        let bb = parse_document_xml(b, &HashMap::new());
        let sa: Vec<String> = ba.iter().map(block_sig).collect();
        let sb: Vec<String> = bb.iter().map(block_sig).collect();
        let ops = pair_replacements(diff(&sa, &sb), DEFAULT_SIMILARITY);
        let ins = ops.iter().filter(|o| o.typ == OpType::Insert).count();
        let eq = ops.iter().filter(|o| o.typ == OpType::Equal).count();
        assert_eq!(ins, 1);
        assert_eq!(eq, 2);
    }

    #[test]
    fn base64_roundtrip_known_vector() {
        assert_eq!(base64_encode(b"Man"), "TWFu");
        assert_eq!(base64_encode(b"Ma"), "TWE=");
        assert_eq!(base64_encode(b"M"), "TQ==");
    }
}
