// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The one definition of a Block's identity. A Block is named by a slug that appears as a tracker
//! label, a pull request title prefix, a branch and a lane scope description token. Every reader
//! and writer of those forms goes through this module.

use std::fmt;

use ix_trace_rs::implements;

/// Longest slug accepted. A syntax bound on one name, not a bound on how many Blocks exist.
pub const MAX_SLUG_BYTES: usize = 64;

/// Sentence every Block order carries.
pub const ORDER_SENTENCE: &str = "IF WORK IS ASSIGNED AS A BLOCK YOU WORK AS EXACTLY 1 BLOCK.";

const PREFIX: &str = "block/";

/// A validated Block slug: lower-case ASCII letters, digits and hyphens, starting with a letter
/// or digit, at most [`MAX_SLUG_BYTES`] bytes.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BlockSlug(String);

impl BlockSlug {
    /// Validates `slug`.
    ///
    /// # Errors
    /// [`InvalidSlug`] when `slug` breaks the grammar.
    #[implements("FR-069-AC-1")]
    pub fn new(slug: &str) -> Result<Self, InvalidSlug> {
        let valid = !slug.is_empty()
            && slug.len() <= MAX_SLUG_BYTES
            && slug
                .bytes()
                .next()
                .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            && slug
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if valid {
            Ok(Self(slug.to_owned()))
        } else {
            Err(InvalidSlug(slug.to_owned()))
        }
    }

    /// The slug text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The tracker label, `block/<slug>`.
    #[must_use]
    #[implements("FR-069-AC-1")]
    pub fn label(&self) -> String {
        format!("{PREFIX}{}", self.0)
    }

    /// The pull request title prefix, `[block/<slug>]`.
    #[must_use]
    #[implements("FR-069-AC-1")]
    pub fn pr_prefix(&self) -> String {
        format!("[{PREFIX}{}]", self.0)
    }

    /// The branch, `block/<slug>`.
    #[must_use]
    #[implements("FR-069-AC-1")]
    pub fn branch(&self) -> String {
        self.label()
    }

    /// The lane scope description token, `block/<slug>:`.
    #[must_use]
    #[implements("FR-069-AC-1")]
    pub fn token(&self) -> String {
        format!("{PREFIX}{}:", self.0)
    }

    /// `text` led by this Block's token: `block/<slug>: <text>`, or the bare token when `text` is
    /// empty. Any token already leading `text` is replaced.
    #[must_use]
    #[implements("FR-069-AC-2")]
    pub fn describe(&self, text: &str) -> String {
        let rest = strip_token(text);
        if rest.is_empty() {
            self.token()
        } else {
            format!("{} {rest}", self.token())
        }
    }

    /// Parses an exact tracker label `block/<slug>`.
    #[must_use]
    #[implements("FR-069-AC-1")]
    pub fn from_label(label: &str) -> Option<Self> {
        label.strip_prefix(PREFIX).and_then(|s| Self::new(s).ok())
    }

    /// Parses a pull request title that starts with `[block/<slug>]`.
    #[must_use]
    #[implements("FR-069-AC-1")]
    pub fn from_pr_title(title: &str) -> Option<Self> {
        let rest = title.strip_prefix('[')?.strip_prefix(PREFIX)?;
        let (slug, _) = rest.split_once(']')?;
        Self::new(slug).ok()
    }

    /// Parses a branch `block/<slug>` or `block/<slug>/…`.
    #[must_use]
    #[implements("FR-069-AC-1")]
    pub fn from_branch(branch: &str) -> Option<Self> {
        let rest = branch.strip_prefix(PREFIX)?;
        let slug = rest.split_once('/').map_or(rest, |(slug, _)| slug);
        Self::new(slug).ok()
    }

    /// Parses the token leading a lane scope description: `block/<slug>:` at byte 0, followed by
    /// one ASCII space or the end of the description.
    #[must_use]
    #[implements("FR-069-AC-2")]
    pub fn from_description(description: &str) -> Option<Self> {
        token_split(description).map(|(slug, _)| slug)
    }
}

impl fmt::Display for BlockSlug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A slug that breaks the grammar.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error(
    "invalid Block slug {0:?}: use lower-case letters, digits and hyphens, starting with a letter or digit, at most 64 bytes"
)]
pub struct InvalidSlug(pub String);

fn token_split(description: &str) -> Option<(BlockSlug, &str)> {
    let rest = description.strip_prefix(PREFIX)?;
    let (slug, after) = rest.split_once(':')?;
    let slug = BlockSlug::new(slug).ok()?;
    if after.is_empty() {
        Some((slug, ""))
    } else {
        after.strip_prefix(' ').map(|text| (slug, text))
    }
}

/// `description` without a leading Block token and the one space after it. Text that is not a
/// token is returned unchanged.
#[must_use]
#[implements("FR-069-AC-3")]
pub fn strip_token(description: &str) -> &str {
    token_split(description).map_or(description, |(_, text)| text)
}

/// `description` without a leading Block token, as an owned optional description: `None` when
/// nothing remains.
#[must_use]
#[implements("FR-069-AC-3")]
pub fn stripped(description: Option<&str>) -> Option<String> {
    description
        .map(strip_token)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// Every Block slug among `labels`, in order and without repeats.
#[must_use]
#[implements("FR-069-AC-1")]
pub fn slugs_of_labels<'a>(labels: impl IntoIterator<Item = &'a str>) -> Vec<BlockSlug> {
    let mut slugs = Vec::new();
    for slug in labels.into_iter().filter_map(BlockSlug::from_label) {
        if !slugs.contains(&slug) {
            slugs.push(slug);
        }
    }
    slugs
}

/// The one Block a ticket belongs to: its only `block/<slug>` label, when its label list is
/// complete. None for no Block label, several, or an incomplete list.
#[must_use]
#[implements("FR-014-AC-12")]
pub fn single_block(labels: &[String], complete: bool) -> Option<BlockSlug> {
    if !complete {
        return None;
    }
    match slugs_of_labels(labels.iter().map(String::as_str)).as_slice() {
        [one] => Some(one.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    fn generated_slugs() -> Vec<String> {
        const ALPHABET: &[u8] = b"a0z9-";
        let mut slugs = vec!["a".to_owned(), "9".repeat(MAX_SLUG_BYTES)];
        for first in [b'a', b'0', b'z', b'9'] {
            for len in 1..=4 {
                for seed in 0..ALPHABET.len().pow(3) {
                    let mut slug = vec![first];
                    let mut n = seed;
                    for _ in 1..len {
                        slug.push(ALPHABET[n % ALPHABET.len()]);
                        n /= ALPHABET.len();
                    }
                    slugs.push(String::from_utf8(slug).unwrap());
                }
            }
        }
        slugs
    }

    #[test]
    #[trace("FR-069-AC-1")]
    fn every_form_of_a_valid_slug_parses_back_to_it() {
        for text in generated_slugs() {
            let slug = BlockSlug::new(&text).unwrap();
            assert_eq!(BlockSlug::from_label(&slug.label()), Some(slug.clone()));
            assert_eq!(
                BlockSlug::from_pr_title(&format!("{} fix it", slug.pr_prefix())),
                Some(slug.clone())
            );
            assert_eq!(BlockSlug::from_branch(&slug.branch()), Some(slug.clone()));
            assert_eq!(
                BlockSlug::from_branch(&format!("{}/part", slug.branch())),
                Some(slug.clone())
            );
            assert_eq!(
                BlockSlug::from_description(&slug.token()),
                Some(slug.clone())
            );
            assert_eq!(
                BlockSlug::from_description(&slug.describe("work it")),
                Some(slug.clone())
            );
        }
    }

    #[test]
    #[trace("FR-069-AC-1")]
    fn invalid_slugs_are_refused_in_every_form() {
        let long = "a".repeat(MAX_SLUG_BYTES + 1);
        for bad in ["", "-a", "A", "aB", "a_b", "a b", "a/b", "ä", long.as_str()] {
            assert!(BlockSlug::new(bad).is_err(), "{bad:?}");
            assert_eq!(BlockSlug::from_label(&format!("block/{bad}")), None);
            assert_eq!(BlockSlug::from_pr_title(&format!("[block/{bad}] x")), None);
            assert_eq!(
                BlockSlug::from_description(&format!("block/{bad}: x")),
                None
            );
        }
    }

    #[test]
    #[trace("FR-069-AC-2")]
    fn only_a_leading_exact_token_is_a_token() {
        assert_eq!(
            BlockSlug::from_description("block/x: work"),
            Some(BlockSlug::new("x").unwrap())
        );
        assert_eq!(
            BlockSlug::from_description("block/x:"),
            Some(BlockSlug::new("x").unwrap())
        );
        for near_miss in [
            "Block/x: work",
            " block/x: work",
            "block/x",
            "block/x:y",
            "block/X: work",
            "see block/x: work",
            "block/x was merged, fix y",
            "block/x:\twork",
        ] {
            assert_eq!(
                BlockSlug::from_description(near_miss),
                None,
                "{near_miss:?}"
            );
            assert_eq!(strip_token(near_miss), near_miss, "{near_miss:?}");
        }
    }

    #[test]
    #[trace("FR-069-AC-3")]
    fn strip_removes_the_token_and_one_space() {
        assert_eq!(strip_token("block/x: keep  this"), "keep  this");
        assert_eq!(strip_token("block/x:"), "");
        assert_eq!(stripped(Some("block/x:")), None);
        assert_eq!(stripped(Some("block/x: text")), Some("text".into()));
        assert_eq!(stripped(None), None);
        let slug = BlockSlug::new("y").unwrap();
        assert_eq!(slug.describe("block/x: text"), "block/y: text");
        assert_eq!(slug.describe(""), "block/y:");
    }

    #[test]
    #[trace("FR-069-AC-1")]
    fn label_slugs_are_deduplicated_in_order() {
        let slugs = slugs_of_labels(["bug", "block/b", "block/a", "block/b", "block/B"]);
        assert_eq!(
            slugs,
            vec![BlockSlug::new("b").unwrap(), BlockSlug::new("a").unwrap()]
        );
    }

    #[test]
    #[trace("FR-014-AC-12")]
    fn a_ticket_names_a_block_only_for_one_label_in_a_complete_list() {
        let labels = |names: &[&str]| {
            names
                .iter()
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>()
        };
        let one = labels(&["bug", "block/limits", "block/limits"]);
        assert_eq!(
            single_block(&one, true),
            Some(BlockSlug::new("limits").unwrap())
        );
        assert_eq!(single_block(&one, false), None);
        assert_eq!(single_block(&labels(&["bug"]), true), None);
        assert_eq!(single_block(&labels(&["block/a", "block/b"]), true), None);
    }
}
