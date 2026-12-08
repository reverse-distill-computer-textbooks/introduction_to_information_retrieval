use std::collections::{BTreeMap, BTreeSet};

fn unique(retrieved: &[usize]) {
    assert_eq!(retrieved.iter().collect::<BTreeSet<_>>().len(), retrieved.len());
}
fn average_precision(retrieved: &[usize], relevant: &BTreeSet<usize>) -> f64 {
    unique(retrieved);
    if relevant.is_empty() { return 0.0; }
    let mut found = 0;
    let mut total = 0.0;
    for (i,d) in retrieved.iter().enumerate() {
        if relevant.contains(d) {
            found += 1;
            total += f64::from(found)/(i+1) as f64;
        }
    }
    total/relevant.len() as f64
}
fn dcg(grades: impl Iterator<Item=u32>, k: usize) -> f64 {
    grades.take(k).enumerate().map(|(i,g)| f64::from((1u32<<g)-1)/((i+2) as f64).log2()).sum()
}
fn ndcg(retrieved: &[usize], judgments: &BTreeMap<usize,u32>, k: usize) -> f64 {
    unique(retrieved);
    let mut grades: Vec<_> = judgments.values().copied().collect();
    assert!(grades.iter().all(|&g|g<=30));
    grades.sort_unstable_by(|a,b|b.cmp(a));
    let ideal = dcg(grades.into_iter(),k);
    if ideal == 0.0 { return 0.0; }
    dcg(retrieved.iter().map(|d|judgments.get(d).copied().unwrap_or(0)),k)/ideal
}
fn direct_gain(grades: &[u32], k: usize) -> f64 {
    (0..k.min(grades.len())).map(|i| {
        f64::from((0..grades[i]).map(|j|1u32<<j).sum::<u32>()) / ((i+2) as f64).log2()
    }).sum()
}
fn permuted_max(a: &mut [u32], k: usize, i: usize) -> f64 {
    if i==a.len() { return direct_gain(a,k); }
    let mut best = 0.0_f64;
    for j in i..a.len() {
        a.swap(i,j);
        best=best.max(permuted_max(a,k,i+1));
        a.swap(i,j);
    }
    best
}
fn main() {
    let mut binary=0;
    for n in 0..7 {
        let retrieved: Vec<_>=(0..n).collect();
        for mask in 0..(1u32<<n) {
            let located: Vec<_>=(0..n).filter(|&i|mask&(1<<i)!=0).collect();
            for missed in 0..4 {
                let relevant: BTreeSet<_>=located.iter().copied().chain(n..n+missed).collect();
                let brute=located.iter().map(|&p|located.iter().filter(|&&j|j<=p).count() as f64/(p+1) as f64).sum::<f64>()
                    / relevant.len().max(1) as f64;
                assert!((average_precision(&retrieved,&relevant)-brute).abs()<1e-12);
                binary += 1;
            }
        }
    }
    let mut graded=0;
    for n in 0..81u32 {
        let grades=[n%3,n/3%3,n/9%3,n/27%3];
        let qrels=grades.into_iter().enumerate().collect();
        for k in 0..5 {
            let maximum=permuted_max(&mut grades.clone(),k,0);
            let expected=if maximum > 0.0 { direct_gain(&grades,k)/maximum } else {0.0};
            assert!((ndcg(&[0,1,2,3],&qrels,k)-expected).abs()<1e-12);
            graded+=1;
        }
    }
    assert_eq!(ndcg(&[8],&BTreeMap::from([(0,2),(8,1)]),1),1.0/3.0);
    assert_eq!(ndcg(&[9],&BTreeMap::from([(0,2)]),3),0.0);
    assert_eq!(ndcg(&[],&BTreeMap::from([(0,2)]),3),0.0);
    println!("{binary} AP and {graded} nDCG oracle cases, plus 3 edge fixtures");
}
