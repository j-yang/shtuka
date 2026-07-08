//! shtuka-core: clinical trial document diff — CDISC adapter + app features.
//!
//! Self-contained: this crate owns both the structured [`treediff`] algebra
//! (tree diff / lossless patch / change sets) and everything above it:
//! - Format engines (PDF, Word, Excel, PowerPoint, plain text, folders) and
//!   alignment algorithms (LCS, inline, lines, grid).
//! - CDISC define.xml tree diff with ODM-specific semantics (domain, variable,
//!   codelist, value-level mapping)
//! - RTF table diff with styled-cell alignment
//! - Folder comparison with content-aware Excel fingerprinting
//! - Version history / changelog with snapshot management
//! - A unified [`dispatch`] that routes by extension to the right engine

// Alignment algorithms.
mod lcs;
pub mod inline;
pub mod lines;
pub mod grid;
pub mod unified;
pub mod to_tree;
// Structured tree diff / patch / change algebra (self-contained, no external
// diff-engine dependency).
pub mod treediff;

// Format engines.
pub mod text;
pub mod pdf;
pub mod docx;
pub mod excel;
pub mod pptx;
pub mod folder;

// Clinical-domain modules.
pub mod rtf;
pub mod track;
pub mod xml;

use serde::{Deserialize, Serialize};
use std::path::Path;

// Re-export format result types so the Tauri layer and frontend can use them
// through shtuka_core directly.
pub use docx::DocxResult;
pub use excel::ExcelResult;
pub use pptx::PptxResult;
pub use text::TextResult;
pub use rtf::RtfResult;
pub use track::{Snapshot, SnapshotResult, Track, TrackSummary};

/// Lowercase hex encoding.
pub fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

/// Alias for backwards compatibility with track.rs.
pub use hex as folder_hex;

/// Extract the local name from a potentially namespace-prefixed XML tag name.
/// `"w:p"` → `"p"`, `"p"` → `"p"`.
pub(crate) fn xml_local_name(raw: &[u8]) -> String {
    let s = String::from_utf8_lossy(raw);
    match s.rsplit_once(':') {
        Some((_, local)) => local.to_string(),
        None => s.into_owned(),
    }
}

/// The unified diff result the frontend consumes. Exactly one of the
/// format-specific fields is set.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct DiffResult {
    #[serde(rename = "fileType")]
    pub file_type: String,
    #[serde(rename = "pathA")]
    pub path_a: String,
    #[serde(rename = "pathB")]
    pub path_b: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<TextResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excel: Option<ExcelResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docx: Option<DocxResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtf: Option<RtfResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pptx: Option<PptxResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub xml: Option<xml::XmlResult>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
}

/// Dispatch routes a file pair to the right diff engine by extension.
/// An empty path on one side means the file is absent there.
pub fn dispatch(path_a: &str, path_b: &str) -> Result<DiffResult, String> {
    let ext = ext_of(path_a)
        .or_else(|| ext_of(path_b))
        .unwrap_or_default();

    let mut res = DiffResult {
        path_a: path_a.into(),
        path_b: path_b.into(),
        ..Default::default()
    };

    match ext.as_str() {
        "xlsx" | "xls" | "xlsm" => {
            let opts = excel::ExcelOptions {
                detect_header: true,
                lock_columns: true,
            };
            let r = excel::excel_diff_with(path_a, path_b, &opts)?;
            res.file_type = "excel".into();
            res.excel = Some(r);
        }
        "docx" => {
            let r = docx::docx_diff(path_a, path_b)?;
            res.file_type = "docx".into();
            res.docx = Some(r);
        }
        "doc" => {
            return Err("legacy .doc format not supported (please convert to .docx)".into());
        }
        "rtf" => {
            let r = rtf::rtf_diff(path_a, path_b)?;
            res.file_type = "rtf".into();
            res.rtf = Some(r);
        }
        "pptx" => {
            let r = pptx::pptx_diff(path_a, path_b)?;
            res.file_type = "pptx".into();
            res.pptx = Some(r);
        }
        "pdf" => {
            let r = pdf::pdf_diff(path_a, path_b)?;
            res.file_type = "text".into();
            res.text = Some(r);
        }
        "xml" => {
            let r = xml::xml_diff(path_a, path_b)?;
            res.file_type = "xml".into();
            res.xml = Some(r);
        }
        _ => {
            let r = text::text_diff(path_a, path_b).map_err(|e| e.to_string())?;
            res.file_type = "text".into();
            res.text = Some(r);
        }
    }

    Ok(res)
}

fn ext_of(path: &str) -> Option<String> {
    if path.is_empty() {
        return None;
    }
    Path::new(path)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .filter(|e| !e.is_empty())
}
