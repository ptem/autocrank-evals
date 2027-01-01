+++
title = "System of distinct representatives for an arbitrary family of finite sets"
kind = "claim"
deps = ["finite-set-family-transversal", "product-finite-discrete-compact-fip"]
+++

## Statement

Let $I$ be an arbitrary (possibly uncountable) index set, let $X$ be a set, and let $(A_i)_{i \in I}$ be a family of finite subsets of $X$. Suppose that $\left|\bigcup_{i \in F} A_i\right| \ge |F|$ for every finite subset $F \subseteq I$. Then there exists an injective map $f : I \to X$ such that $f(i) \in A_i$ for every $i \in I$.

## Proof

1. First check that every set $A_i$ ($i \in I$) is nonempty: applying the union-size hypothesis to the singleton subset $F = \{i\}$ gives $|A_i| \ge 1$.
2. By `finite-set-family-transversal`, for every finite subset $F \subseteq I$, there exists an injective choice map $f_F : F \to X$ with $f_F(i) \in A_i$ for all $i \in F$.
3. One might try to extend a partial injective choice map $g : J \to X$ ($J \subseteq I$, $g(i) \in A_i$) to all of $I$ by taking a maximal partial injective choice map under inclusion; however, a maximal partial choice map need not have domain $I$ (even for $I = \{1, 2\}$, $A_1 = \{a, b\}$, $A_2 = \{a\}$, the partial map $1 \mapsto a$ cannot be extended without reassigning $1$).
4. Assembling a global injective choice map $f : I \to X$ from the finite partial solutions using `product-finite-discrete-compact-fip` (without altering previous choices via an unbounded sequence of reassignments) remains to be completed.
