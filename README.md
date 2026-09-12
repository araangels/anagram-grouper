# anagram-grouper

Anagram classes are equivalence classes over words under letter multiset
equality. This tool reads a word list, reduces each token to a canonical
sorted-letter key, and emits every class that reaches a requested size.

Grouping is case-insensitive and ignores punctuation, so `Listen!` and
`silent` share a key. Keys are held in a hash index, which keeps the pass
linear in the number of words after sorting each key.

```
cargo run --quiet -- words.txt --min-group 2
```

Classes print one per line, tab-separated, largest first. Ties fall back to
lexicographic key order so output is stable across runs.
