+++
title = "Iterated sumset growth bound for the minimizing subset"
kind = "claim"
deps = ["minimizing-subset-absorption"]
+++

## Statement

Under the hypotheses of `minimizing-subset-absorption` (finite nonempty subsets $A, B$ of an abelian group $(G, +)$ with $|A + B| \le K |A|$ and ratio-minimizing nonempty subset $X \subseteq A$ with $K' = |X + B|/|X| \le K$), for every integer $m \ge 0$ we have
$$|X + mB| \le (K')^m |X|,$$
where $0B := \{0\}$ and $mB := B + \dots + B$ ($m$ summands) for $m \ge 1$.

## Proof

1. We argue by induction on the integer $m \ge 0$.
2. For $m = 0$, $0B = \{0\}$ gives $X + 0B = X$, so $|X + 0B| = |X| = (K')^0 |X|$.
3. Suppose $m \ge 0$ and $|X + mB| \le (K')^m |X|$.
4. Because $B$ is finite, $C := mB$ is a finite subset of $G$, and $(m + 1)B = B + mB = B + C$ by associativity and commutativity of $(G, +)$.
5. Applying `minimizing-subset-absorption` to $C = mB$ yields $|X + (m + 1)B| = |X + B + mB| \le K' |X + mB|$.
6. Combining step 5 with the induction hypothesis gives $|X + (m + 1)B| \le K' \cdot (K')^m |X| = (K')^{m+1} |X|$ (using $K' = |X + B|/|X| > 0$ since $X, B$ are nonempty).
7. By induction, $|X + mB| \le (K')^m |X|$ holds for every integer $m \ge 0$.
