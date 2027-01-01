+++
title = "Iterated sum-difference cardinality bound from a single sumset doubling constant"
kind = "claim"
deps = ["sumset-difference-triangle", "minimizing-subset-absorption", "iterated-sumset-expansion"]

[[checks]]
id = "check-sumset-iterated-doubling"
kind = "sanity"
path = "checks/check-sumset-iterated-doubling.py"
description = "Spot-check the minimizing-subset absorption inequality and iterated sum-difference bound using exact rational arithmetic across structured and random finite sets in Z and Z/mZ"
+++

## Statement

Let $(G, +)$ be an abelian group, let $A, B \subseteq G$ be finite nonempty subsets, and let $K > 0$ be a real constant such that $|A + B| \le K |A|$.
Then for all integers $k, \ell \ge 0$,
$$|kB - \ell B| \le K^{k + \ell} |A|,$$
where $0B := \{0\}$ and $mB := B + \dots + B$ ($m$ summands) for $m \ge 1$.

## Proof

1. First note that because $B$ is nonempty, choosing any $b_0 \in B$ yields $|A + B| \ge |A + \{b_0\}| = |A| \ge 1$.
2. Together with the hypothesis $|A + B| \le K |A|$ and $|A| \ge 1$, this implies $K \ge |A + B| / |A| \ge 1$.
3. Because $A$ is finite and nonempty, the finite nonempty set of ratios $\{|Y + B| / |Y| : \emptyset \neq Y \subseteq A\}$ attains a minimum at some nonempty subset $X \subseteq A$.
4. Set $K' := |X + B| / |X|$. Since $X$ and $B$ are nonempty, $|X + B| \ge |X| \ge 1$, so $1 \le K'$; moreover `minimizing-subset-absorption` gives $K' \le K$.
5. Notice also that $X \subseteq A$ implies $1 \le |X| \le |A|$.
6. Fix arbitrary integers $k, \ell \ge 0$, and define the finite subsets $U := kB \subseteq G$ and $V := \ell B \subseteq G$.
7. Verify that both $U$ and $V$ are nonempty: when $k = 0$, $U = \{0\}$ has cardinality $1$; when $k \ge 1$, choosing $b_0 \in B$ gives $k b_0 \in kB = U$. The identical argument shows $V$ is nonempty.
8. Verify that both $U$ and $V$ are finite: $0B = \{0\}$ is finite, and for $m \ge 1$ the map $B^m \to mB$, $(b_1, \dots, b_m) \mapsto b_1 + \dots + b_m$, is surjective, so $|mB| \le |B|^m < \infty$.
9. Since $X$, $U$, and $V$ are finite nonempty subsets of the abelian group $(G, +)$, `sumset-difference-triangle` applies to $(X, U, V)$ and yields $|X|\,|U - V| \le |X + U|\,|X + V|$.
10. Substituting $U = kB$ and $V = \ell B$ into step 9 gives $|X|\,|kB - \ell B| \le |X + kB|\,|X + \ell B|$.
11. Applying `iterated-sumset-expansion` with $m = k \ge 0$ gives $|X + kB| \le (K')^k |X|$.
12. Applying `iterated-sumset-expansion` with $m = \ell \ge 0$ gives $|X + \ell B| \le (K')^\ell |X|$.
13. Because all factors in steps 11 and 12 are nonnegative, multiplying the two inequalities yields $|X + kB|\,|X + \ell B| \le (K')^k (K')^\ell |X|^2 = (K')^{k + \ell} |X|^2$.
14. Chaining step 10 with step 13 gives $|X|\,|kB - \ell B| \le (K')^{k + \ell} |X|^2$.
15. Since $X$ is nonempty, $|X| \ge 1 > 0$; dividing both sides of step 14 by $|X|$ produces $|kB - \ell B| \le (K')^{k + \ell} |X|$.
16. Because $0 < K' \le K$ (step 4) and $k + \ell \ge 0$, monotonicity of nonnegative powers gives $(K')^{k + \ell} \le K^{k + \ell}$.
17. Combining step 15, step 16, and $|X| \le |A|$ (step 5) yields $|kB - \ell B| \le (K')^{k + \ell} |X| \le K^{k + \ell} |A|$.
18. Let us double-check the degenerate boundary cases explicitly: when $k = \ell = 0$, $0B - 0B = \{0\}$ has cardinality $1 \le K^0 |A| = |A|$; when $\ell = 0$ and $k \ge 1$, $kB - \{0\} = kB$ has $|kB| \le K^k |A|$; when $k = 0$ and $\ell \ge 1$, $\{0\} - \ell B = -\ell B$ has cardinality $|\ell B| \le K^\ell |A|$.
19. Note also that although step 11 bounds $|X + kB|$ only for the minimizing subset $X \subseteq A$ rather than for $A$ itself, dividing by $|X|$ in step 15 cancels one factor of $|X|$ and leaves a single factor $|X| \le |A|$, which is why no lower bound on $|X|/|A|$ is needed.
20. Finally, note that the abelian-group hypothesis on $(G, +)$ discharges the hypotheses of all three upstream dependencies `sumset-difference-triangle`, `minimizing-subset-absorption`, and `iterated-sumset-expansion`.
21. This completes the proof of $|kB - \ell B| \le K^{k + \ell} |A|$ for all integers $k, \ell \ge 0$.
