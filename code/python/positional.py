"""Exact phrase queries over pretokenized documents."""
from itertools import product


class Index:
    def __init__(self, docs):
        self.postings = {}
        for doc_id, doc in enumerate(docs):
            for pos, term in enumerate(doc):
                self.postings.setdefault(term, {}).setdefault(doc_id, set()).add(pos)

    def phrase(self, terms):
        if not terms:
            return []
        matching = [self.postings.get(t, {}) for t in terms]
        hits = []
        for doc_id, starts in matching[0].items():
            if not all(doc_id in postings for postings in matching[1:]):
                continue
            for start in sorted(starts):
                if all(start+offset in postings[doc_id]
                       for offset, postings in enumerate(matching[1:], 1)):
                    hits.append((doc_id, start))
        return hits

    def conjunction(self, terms):
        if not terms:
            return []
        postings = [self.postings.get(t, {}) for t in set(terms)]
        pivot = min(postings, key=len)
        return sorted(i for i in pivot if all(i in p for p in postings))


def strings(alphabet, max_len):
    return [p for n in range(max_len+1) for p in product(alphabet, repeat=n)]


def main():
    docs = strings(("moon", "gate"), 7)
    queries = strings(("moon", "gate", "dust"), 4)
    index = Index(docs)
    for q in queries:
        phrases = [(i, p) for i, d in enumerate(docs) if q
                   for p in range(len(d)) if d[p:p+len(q)] == q]
        and_docs = [i for i, d in enumerate(docs) if q and set(q) <= set(d)]
        assert index.phrase(q) == phrases
        assert index.conjunction(q) == and_docs
    print(f"{len(queries)*len(docs)} query/document pairs checked for each operation")


if __name__ == "__main__":
    main()
