use std::collections::{BTreeMap, BTreeSet};

type Occurrences = BTreeMap<usize, BTreeSet<usize>>;
struct Index<'a>(BTreeMap<&'a str, Occurrences>);

impl<'a> Index<'a> {
    fn new(docs: &[Vec<&'a str>]) -> Self {
        let mut p = BTreeMap::<_, Occurrences>::new();
        for (doc, tokens) in docs.iter().enumerate() {
            for (pos, token) in tokens.iter().copied().enumerate() {
                p.entry(token).or_default().entry(doc).or_default().insert(pos);
            }
        }
        Self(p)
    }

    fn lists(&self, q: &[&str]) -> Option<Vec<&Occurrences>> {
        q.iter().map(|t| self.0.get::<str>(*t)).collect()
    }

    fn phrase(&self, q: &[&str]) -> Vec<(usize,usize)> {
        let mut hits = Vec::new();
        let Some(lists) = self.lists(q) else { return hits };
        let Some((first,rest)) = lists.split_first() else { return hits };
        for (&doc, starts) in first.iter() {
            let same_doc: Option<Vec<_>> = rest.iter().map(|d| d.get(&doc)).collect();
            let Some(positions) = same_doc else { continue };
            for &start in starts {
                if positions.iter().enumerate().all(|(j, p)| {
                    start.checked_add(j+1).is_some_and(|x| p.contains(&x))
                }) {
                    hits.push((doc,start));
                }
            }
        }
        hits
    }

    fn conjunction(&self, q: &[&str]) -> Vec<usize> {
        let Some(lists) = self.lists(q) else { return Vec::new() };
        let Some(smallest) = lists.iter().min_by_key(|p| p.len()) else { return Vec::new() };
        smallest.keys().copied().filter(|d| lists.iter().all(|p| p.contains_key(d))).collect()
    }
}

fn strings<'a>(alphabet: &[&'a str], max_len: usize) -> Vec<Vec<&'a str>> {
    let mut all = vec![vec![]];
    let mut layer = vec![vec![]];
    for _ in 0..max_len {
        let mut next = Vec::new();
        for prior in &layer {
            for &t in alphabet {
                let mut w = prior.clone();
                w.push(t);
                next.push(w);
            }
        }
        all.extend(next.iter().cloned());
        layer = next;
    }
    all
}

fn main() {
    let docs = strings(&["moon", "gate"], 7);
    let queries = strings(&["moon","gate","dust"],4);
    let index = Index::new(&docs);
    for q in &queries {
        let mut phrases = Vec::new();
        let mut and_docs = Vec::new();
        if !q.is_empty() {
            for (i,d) in docs.iter().enumerate() {
                phrases.extend(d.windows(q.len()).enumerate().filter(|(_,w)| *w==q).map(|(p,_)|(i,p)));
                if q.iter().all(|token|d.contains(token)) { and_docs.push(i); }
            }
        }
        assert_eq!(index.phrase(q),phrases);
        assert_eq!(index.conjunction(q),and_docs);
    }
    println!("{} query/document pairs checked for each operation",queries.len()*docs.len());
}
