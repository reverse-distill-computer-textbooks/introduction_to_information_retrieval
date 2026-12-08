"""Binary AP and graded nDCG under explicit evaluation conventions."""
from itertools import permutations, product
from math import isclose, log2


def average_precision(retrieved, relevant):
    assert len(set(retrieved)) == len(retrieved), "duplicate ranked ID"
    if not relevant:
        return 0.0
    found, total = 0, 0.0
    for rank, doc in enumerate(retrieved, 1):
        if doc in relevant:
            found += 1
            total += found/rank
    return total/len(relevant)


def dcg(grades, k):
    return sum((2**g - 1)/log2(i+2) for i,g in enumerate(grades[:k]))


def ndcg(retrieved, judgments, k):
    assert k >= 0 and all(0 <= g <= 30 for g in judgments.values())
    assert len(set(retrieved)) == len(retrieved), "duplicate ranked ID"
    ideal = dcg(sorted(judgments.values(), reverse=True), k)
    actual = dcg([judgments.get(d, 0) for d in retrieved], k)
    return actual/ideal if ideal else 0.0


def direct_gain(grades, k):
    # Expand 2**g-1 into g successive binary place values.
    return sum(sum(1 << j for j in range(g))/log2(i+2)
               for i,g in enumerate(grades) if i < k)


def main():
    binary = 0
    for n in range(7):
        for flags in product((0,1), repeat=n):
            for missed in range(4):
                located = [i for i,v in enumerate(flags) if v]
                relevant = set(located) | set(range(n,n+missed))
                brute = sum(sum(j<=i for j in located)/(i+1) for i in located)/max(1,len(relevant))
                assert isclose(average_precision(list(range(n)),relevant),brute,abs_tol=1e-12)
                binary += 1
    graded = 0
    for grades in product(range(3), repeat=4):
        qrels = dict(enumerate(grades))
        for k in range(5):
            all_orders = permutations(grades)
            optimum = max(direct_gain(p,k) for p in all_orders)
            target = direct_gain(grades,k)/optimum if optimum else 0.0
            assert isclose(ndcg([0,1,2,3],qrels,k),target,abs_tol=1e-12)
            graded += 1
    assert ndcg([8],{0:2,8:1},1) == 1/3      # ideal includes omitted rank-one document
    assert ndcg([9],{0:2},3) == 0.0           # convention: unjudged receives zero
    assert ndcg([],{0:2},3) == 0.0
    print(f"{binary} AP and {graded} nDCG oracle cases, plus 3 edge fixtures")


if __name__ == "__main__":
    main()
