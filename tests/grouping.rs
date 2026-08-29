use anagram_grouper::{group_words, key_for, render, split_words};

fn classes(words: &[&str], min_group: usize) -> Vec<Vec<String>> {
    group_words(words.iter().copied(), min_group)
        .into_iter()
        .map(|group| group.words)
        .collect()
}

#[test]
fn key_ignores_case_and_punctuation() {
    assert_eq!(key_for("Listen!"), key_for("silent"));
    assert_eq!(key_for("LiStEn"), key_for("tinsel"));
}

#[test]
fn key_rejects_empty_input() {
    assert_eq!(key_for(""), None);
    assert_eq!(key_for("..."), None);
}

#[test]
fn groups_a_simple_pair() {
    let got = classes(&["listen", "silent", "planet"], 2);
    assert_eq!(
        got,
        vec![vec!["listen".to_string(), "silent".to_string()]]
    );
}

#[test]
fn min_group_one_keeps_singletons() {
    let got = classes(&["alpha", "beta"], 1);
    assert_eq!(got.len(), 2);
}

#[test]
fn larger_classes_sort_first() {
    let got = classes(&["stop", "pots", "tops", "spot", "cat", "act"], 2);
    assert_eq!(got[0].len(), 4);
    assert_eq!(got[1], vec!["act".to_string(), "cat".to_string()]);
}

#[test]
fn render_uses_tabs_and_newlines() {
    let groups = group_words(["eat", "tea", "ate"], 2);
    assert_eq!(render(&groups), "ate\teat\ttea\n");
}

#[test]
fn split_words_handles_mixed_separators() {
    assert_eq!(
        split_words("one, two\nthree\tfour"),
        vec!["one", "two", "three", "four"]
    );
}
