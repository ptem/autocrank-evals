+++
title = "Injective choice function for a finite family of finite sets under the union-size condition"
kind = "claim"
+++

## Statement

Let $F$ be a finite index set, let $X$ be a set, and let $(A_i)_{i \in F}$ be a family of finite subsets of $X$ such that $\left|\bigcup_{i \in S} A_i\right| \ge |S|$ for every subset $S \subseteq F$. Then there exists an injective map $f : F \to X$ with $f(i) \in A_i$ for all $i \in F$.

## Proof

1. Proceed by strong induction on $n := |F| \ge 0$ (with $n = 0$ vacuous and $n = 1$ immediate since $|A_{i_0}| \ge 1$).
2. Assume $n \ge 2$ and the claim holds for all finite families of strictly fewer than $n$ sets.
3. Case 1: for every nonempty proper subset $S \subsetneq F$, $\left|\bigcup_{i \in S} A_i\right| \ge |S| + 1$. Pick any $i_0 \in F$ and $x_0 \in A_{i_0}$ (nonempty since $|A_{i_0}| \ge 1$), set $F' := F \setminus \{i_0\}$ and $A'_i := A_i \setminus \{x_0\}$ for $i \in F'$. For every nonempty $S \subseteq F'$, $\left|\bigcup_{i \in S} A'_i\right| \ge \left|\bigcup_{i \in S} A_i\right| - 1 \ge |S|$, so the induction hypothesis gives an injective $f' : F' \to X \setminus \{x_0\}$; extending by $f(i_0) := x_0$ works.
4. Case 2: there exists a nonempty proper subset $S \subsetneq F$ with $\left|\bigcup_{i \in S} A_i\right| = |S|$. Set $Y := \bigcup_{i \in S} A_i$ ($|Y| = |S|$). By the induction hypothesis on $(A_i)_{i \in S}$, pick an injective $f_1 : S \to Y$ (necessarily a bijection onto $Y$).
5. For each $j \in F \setminus S$, set $B_j := A_j \setminus Y$. For every $T \subseteq F \setminus S$, $\left|\bigcup_{j \in T} B_j\right| = \left|\bigcup_{i \in S \cup T} A_i\right| - |Y| \ge |S \cup T| - |S| = |T|$.
6. By the induction hypothesis on $(B_j)_{j \in F \setminus S}$, pick an injective $f_2 : F \setminus S \to X \setminus Y$; combining $f_1$ and $f_2$ yields an injective $f : F \to X$ with $f(i) \in A_i$ for all $i \in F$.
