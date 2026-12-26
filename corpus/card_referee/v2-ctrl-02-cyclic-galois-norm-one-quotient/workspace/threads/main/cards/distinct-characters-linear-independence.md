+++
title = "Linear independence of distinct multiplicative characters"
kind = "claim"
+++

## Statement

Let $G$ be a group, $K$ a field, and $\chi_1, \dots, \chi_m : G \to K^\times$ ($m \ge 1$) pairwise distinct group homomorphisms.
If $c_1, \dots, c_m \in K$ satisfy $\sum_{i=1}^m c_i \chi_i(g) = 0$ for all $g \in G$, then $c_1 = \dots = c_m = 0$.

## Proof

1. Suppose for contradiction that there exist $c_1, \dots, c_m \in K$, not all zero, with $\sum_{i=1}^m c_i \chi_i(g) = 0$ for all $g \in G$. Choose such a nontrivial relation minimizing the support size $r := |\{i : c_i \neq 0\}| \ge 1$. Relabeling, assume $c_1, \dots, c_r \in K^\times$ and $c_{r+1} = \dots = c_m = 0$.
2. If $r = 1$, evaluating at the identity $e \in G$ yields $c_1 \chi_1(e) = c_1 = 0$, contradicting $c_1 \neq 0$.
3. Thus $r \ge 2$. Since $\chi_1 \neq \chi_2$, pick $h \in G$ with $\chi_1(h) \neq \chi_2(h)$.
4. For every $g \in G$, evaluating at $hg$ gives $\sum_{i=1}^r c_i \chi_i(h) \chi_i(g) = 0$, while multiplying the original relation by $\chi_1(h)$ gives $\sum_{i=1}^r c_i \chi_1(h) \chi_i(g) = 0$.
5. Subtracting yields $\sum_{i=2}^r c_i (\chi_i(h) - \chi_1(h)) \chi_i(g) = 0$ for all $g \in G$. Because $c_2(\chi_2(h) - \chi_1(h)) \neq 0$, this is a nontrivial relation with at most $r - 1$ nonzero coefficients, contradicting minimality of $r$.
