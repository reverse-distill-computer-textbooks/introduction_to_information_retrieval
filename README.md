# Introduction to Information Retrieval

Independent study notes for *Introduction to Information Retrieval* by Christopher D. Manning, Prabhakar Raghavan, and Hinrich Schütze (Cambridge University Press, 2008; ISBN 9780521865715). The [publisher's front matter](https://assets.cambridge.org/97805218/65715/frontmatter/9780521865715_frontmatter.pdf) identifies the print edition; the [authors' April 2009 online contents](https://nlp.stanford.edu/IR-book/pdf/00front.pdf#page=7) supplies the more detailed subsection numbering. Where numbering differs, this guide explicitly follows the online contents. Notes, checks, diagrams, and code are original, not copied textbook pages or solutions.

## Read the guide locally

From the repository root:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Open <http://127.0.0.1:8000/> for full-text search, chapter and section navigation, and highlighted code previews. The reader uses pinned CDN libraries. The [reading map](chapters/start.md), Markdown, and runnable labs can also be used without the web reader.

## Run Python and Rust labs

```sh
for lab in positional ranking; do
  python3 "code/python/$lab.py" || exit 1
  rustc --edition=2021 -D warnings -O "code/rust/$lab.rs" -o "/tmp/ir-$lab" || exit 1
  "/tmp/ir-$lab" || exit 1
done
```

- [Token positions and exact phrases](chapters/lab-positional.md): compare an inverted index with direct document scans, including repeated terms and overlapping matches.
- [Evaluate ranked results](chapters/lab-ranking.md): calculate AP and nDCG, and compare with quadratic counting and exhaustive ideal rankings.

The [MIT license](LICENSE) applies only to original repository material.
