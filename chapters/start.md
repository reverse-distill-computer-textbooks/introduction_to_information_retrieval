# How to use this guide

A search engine has three separate jobs: find candidates, order useful results, and demonstrate that real users benefit. A change can improve one job while hurting another. Use the book’s sequence to learn the components, and use the routes below to debug a specific question.

## Build an index that preserves the evidence

Read [Boolean retrieval](01.md), [postings](02.md), [dictionary lookup](03.md), and [index construction](04.md). Run the [positional lab](lab-positional.md) to see why words that appear in the same document do not necessarily form a phrase. Then read [compression](05.md) to make the same evidence cheaper to store and move.

## Rank, then test whether ranking helped

Read how term weights become scores in [Chapter 6](06.md), how a complete search system spends its scoring budget in [Chapter 7](07.md), and how evaluation separates relevance from performance in [Chapter 8](08.md). Run the [ranking lab](lab-ranking.md) before comparing systems. Numerical metric results need a stated cutoff, gain definition, and judgment policy.

## Compare models without confusing their tasks

[Probabilistic retrieval](11.md) and [query likelihood](12.md) rank candidate documents for a particular query. [Text classification](13.md) assigns fixed labels. [Clustering](16.md) proposes groupings without those labels. To understand search on a linked collection, continue through [web characteristics](19.md), [crawling and indexes](20.md), and [link analysis](21.md).

## Debug one layer before tuning another

Keep a three-document collection small enough to check by hand. Start with expected token boundaries and offsets. Then inspect candidates, individual score components, the top results, and the relevance judgments. If a relevant document is missing from the candidate set, retuning its score cannot bring it back.
