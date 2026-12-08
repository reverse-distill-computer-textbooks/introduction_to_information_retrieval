# Lab: Exact phrases from token positions

## Document matches are not phrase matches

A conjunction asks whether every query term appears in a document, regardless of order and adjacency. An exact phrase also requires each term to appear at the intended offset from a common start. In a seven-token document, the same term can occur repeatedly and contribute several possible starts. You cannot decide which starts are valid using only a document-ID posting.

![The query moon gate follows offsets 0 to 1 and 3 to 4 in the first document; separate occurrence offsets prevent a match in the second.](../images/positional-postings.svg)

## Keep starts and document IDs distinct

The index maps each token to document IDs and then to positions within each document. For a phrase, take a start from the first term and check that offset 1 contains the second term, offset 2 the third, and so on. For conjunction, start with the rarest posting list by document count and check membership in the rest. Results are sorted by document ID, then start position where applicable.

- [Python implementation](../code/python/positional.py)
- [Rust implementation](../code/rust/positional.rs)

## Verify the lookup against a plain scan

Both versions check 30,855 query/document combinations for each of the two operations. All token sequences up to length seven over two terms become documents; all queries up to length four over those terms and an absent term are tested. The reference phrase search uses token windows, rather than reconstructing postings. Empty queries return no hits by convention. The inputs are already tokenized, so the lab does not prescribe normalization or punctuation handling.

For a larger experiment, collect elapsed time, posting lengths, and the number of candidate starts separately. Changing the data structure should affect cost, not which results match.

See [Boolean retrieval](01.md) and [term positions](02.md).
