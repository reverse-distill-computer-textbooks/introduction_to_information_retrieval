# Lab: Evaluate ranked results

## A missing document still counts

Suppose documents A, B and C are judged relevant. The ranking [B, X, A] finds a relevant document at ranks 1 and 3. Average precision is (1 + 2/3)/3 = 5/9: the denominator includes C even though it did not appear. Dividing by the number of hits instead would reward systems that fail to retrieve relevant documents.

## Decide how strongly the top ranks matter

With graded judgments, use a gain of 2^g − 1 and divide by log₂(rank + 1). Add through rank k for DCG@k. Divide by the DCG of the ideal ranking over the judged collection to get nDCG@k. The ideal is not a reordering of just the hits: if the only retrieved document has grade 1 but an omitted document has grade 2, nDCG@1 is 1/3.

- [Python implementation](../code/python/ranking.py)
- [Rust implementation](../code/rust/ranking.rs)

## Make conventions explicit before comparing runs

The lab assigns zero gain to unjudged documents, rejects duplicate ranked IDs, and returns zero when the ideal gain is zero. Those choices are conventions, not claims that an unjudged result is certainly irrelevant or that every benchmark aggregates zero-ideal queries the same way.

Per language, 508 average-precision cases compare prefix counting with a separate quadratic reference. For graded retrieval, 405 cases compare against the maximum DCG of every permutation, covering repeated grades, all-zero targets, and cutoffs 0 through 4. The tests add three explicit cases for missing best results, unjudged results, and an empty run.

See [Chapter 8](08.md) for metric choice and limits.
