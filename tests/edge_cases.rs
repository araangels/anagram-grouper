use anagram_grouper::group_words;

#[test]
fn min_group_two_drops_singletons() {
    let groups = group_words(["salt", "last", "slat", "mint"], 2);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].words, vec!["last", "salt", "slat"]);
}

#[test]
fn duplicate_tokens_do_not_inflate_classes() {
    let groups = group_words(["star", "star", "rats"], 2);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].words.len(), 2);
}

#[test]
fn empty_input_yields_no_classes() {
    assert!(group_words(Vec::<String>::new(), 1).is_empty());
}
