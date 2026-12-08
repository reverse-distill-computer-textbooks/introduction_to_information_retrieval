# Table of Notation

[Publisher front matter](https://assets.cambridge.org/97805218/65715/frontmatter/9780521865715_frontmatter.pdf)

## A quick companion key

| Notation used here | How to read it |
| --- | --- |
| `d`, `q`, `t` | A document, a query, and a term. Ask which tokenizer and collection define the term. |
| `N`, `df(t)`, `tf(t,d)` | Number of documents, number of documents containing a term, and count of the term within one document. |
| `P(A given B)` | Conditional probability: the denominator considers only cases in B. |
| `x · y`, `‖x‖` | A dot product and a norm. A cosine divides the dot product by both nonzero norms. |
| TP, FP, FN | Relevant retrieved, nonrelevant retrieved, and relevant missed results for one relevance definition. |
| `A[i,j]`, `P[i,j]`, `π[i]` | Adjacency from i to j, transition probability from i to j, and stationary mass at i. |

## Check the units

A result like `tf=12`, `df=3` is consistent if 12 occurrences fall in only 3 documents. With `N=100`, the unsmoothed term specificity `log(N/df)` is about 3.51 in natural-log units. The symbol is meaningful only after specifying the weighting convention and log base. A graph edge count, a number of relevant documents, and a probability are not interchangeable, even when notation is overloaded elsewhere.
