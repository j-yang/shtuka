//! Structured tree diff / patch / change algebra.
//!
//! A small, self-contained algebra over trees: every structure is a tree, and a
//! tree is a *section* of a `location → value` map. Diff and a lossless patch
//! algebra (`diff` / `apply` / `invert` / `compose`) are defined once on that
//! object; there is no per-format machinery here. Format engines elsewhere in
//! shtuka-core turn documents (XML, spreadsheets, text, …) into a [`tree::TreeNode`]
//! and then use this module.
//!
//! - [`section`] — the flat `location → value` form of a tree.
//! - [`patch`] — the lossless patch algebra over sections.
//! - [`tree`] — the nested [`tree::TreeNode`] view and its structural
//!   [`tree::tree_diff`].
//! - [`change`] — a diff/patch tagged with version metadata for the changelog.

pub mod change;
pub mod patch;
pub mod section;
pub mod tree;

/// serde helpers for the location-keyed maps. A [`section::Location`] is a
/// `Vec<String>`, and JSON object keys must be strings — so the derived map
/// serialization ("key must be a string") fails for JSON. These (de)serialize
/// such maps as a sequence of `[key, value]` pairs instead, keeping the
/// in-memory type a `BTreeMap` and the ordering canonical while making
/// `Patch`/`Section` round-trip through JSON.
pub(crate) mod loc_map_serde {
    use serde::de::{Deserialize, Deserializer};
    use serde::ser::{Serialize, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<K, V, S>(map: &BTreeMap<K, V>, ser: S) -> Result<S::Ok, S::Error>
    where
        K: Serialize + Ord,
        V: Serialize,
        S: Serializer,
    {
        ser.collect_seq(map.iter())
    }

    pub fn deserialize<'de, K, V, D>(de: D) -> Result<BTreeMap<K, V>, D::Error>
    where
        K: Deserialize<'de> + Ord,
        V: Deserialize<'de>,
        D: Deserializer<'de>,
    {
        let pairs: Vec<(K, V)> = Vec::deserialize(de)?;
        Ok(pairs.into_iter().collect())
    }
}
