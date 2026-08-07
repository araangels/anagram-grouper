//! Anagram grouping primitives.
//!
//! A word is reduced to a canonical key by lowercasing it, dropping every
//! non-alphabetic character, and sorting the remaining letters. Two words sit
//! in the same class exactly when their keys are equal, so the whole pass is a
//! single traversal of a hash index keyed by that canonical form.

use std::collections::HashMap;

/// One anagram class: a canonical key plus the words that produced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub key: String,
    pub words: Vec<String>,
}

/// Reduce a word to its anagram key.
///
/// Returns `None` when the token carries no letters at all, which keeps
/// punctuation-only fragments out of the index.
pub fn key_for(word: &str) -> Option<String> {
    let mut letters: Vec<char> = word
        .chars()
        .filter(|c| c.is_alphabetic())
        .flat_map(|c| c.to_lowercase())
        .collect();
    if letters.is_empty() {
        return None;
    }
    letters.sort_unstable();
    Some(letters.into_iter().collect())
}

/// Group words, keeping only classes with at least `min_group` members.
///
/// The floor is clamped to one. Classes are ordered by descending size and
/// then by key, so repeated runs over the same input print identically.
pub fn group_words<I, S>(words: I, min_group: usize) -> Vec<Group>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let floor = min_group.max(1);
    let mut index: HashMap<String, Vec<String>> = HashMap::new();

    for raw in words {
        let word = raw.as_ref().trim();
        if word.is_empty() {
            continue;
        }
        if let Some(key) = key_for(word) {
            index.entry(key).or_default().push(word.to_string());
        }
    }

    let mut groups: Vec<Group> = index
        .into_iter()
        .map(|(key, mut words)| {
            words.sort();
            words.dedup();
            Group { key, words }
        })
        .filter(|group| group.words.len() >= floor)
        .collect();

    groups.sort_by(|left, right| {
        right
            .words
            .len()
            .cmp(&left.words.len())
            .then_with(|| left.key.cmp(&right.key))
    });
    groups
}

/// Render classes as tab-separated lines, one class per line.
pub fn render(groups: &[Group]) -> String {
    let mut out = String::new();
    for group in groups {
        out.push_str(&group.words.join("\t"));
        out.push('\n');
    }
    out
}

/// Split the raw text of a word list on whitespace and commas.
pub fn split_words(text: &str) -> Vec<&str> {
    text.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|word| !word.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_is_case_and_punctuation_insensitive() {
        assert_eq!(key_for("Listen!"), key_for("silent"));
    }

    #[test]
    fn key_skips_letterless_tokens() {
        assert_eq!(key_for("---"), None);
    }

    #[test]
    fn split_words_handles_commas() {
        assert_eq!(split_words("one, two\nthree"), vec!["one", "two", "three"]);
    }
}
