# anagram-grouper

Anagram classes are equivalence classes over words under letter multiset
equality. This tool reads a word list, reduces each token to a canonical
sorted-letter key, and emits every class that reaches a requested size.

```
cargo run --quiet -- words.txt --min-group 2
```
