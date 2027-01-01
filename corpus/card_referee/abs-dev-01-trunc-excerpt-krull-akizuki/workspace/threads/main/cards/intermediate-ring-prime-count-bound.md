+++
title = "Prime-ideal count bound for quotients of overrings in finite extensions"
kind = "claim"
sources = ["ref-ca#overring-lengths"]
+++

## Statement

Let $A$ be a $1$-dimensional Noetherian integral domain with fraction field $K$, let $L/K$ be a finite field extension of degree $d = [L : K]$, let $B$ be an intermediate ring $A \subseteq B \subseteq L$, and let $J \subseteq B$ be a nonzero ideal. Choose any nonzero $a \in J \cap A$. Then $B/J$ is an Artinian ring of finite $A$-module length satisfying $\ell_A(B/J) \le d \cdot \ell_A(A / aA)$, and the number of prime ideals of $B$ containing $J$ is at most $d \cdot \ell_A(A / aA)$.

## Proof

1. First verify that $J \cap A$ is nonzero so that such an element $a$ exists. Choose any nonzero $b \in J \subseteq L$. Because $L/K$ is a finite extension, $b$ is algebraic over $K$; clearing denominators gives a polynomial relation $c_m b^m + \dots + c_1 b + c_0 = 0$ with $c_j \in A$ not all zero. Taking such a relation of minimal degree $m \ge 1$, we have $c_0 \ne 0$ (otherwise $b(c_m b^{m-1} + \dots + c_1) = 0$ in the integral domain $L$ would give a lower-degree relation). Hence $-c_0 = b(c_m b^{m-1} + \dots + c_1) \in J \cap A \setminus \{0\}$.
2. Fix any nonzero $a \in J \cap A$. Since $a B \subseteq J$, the canonical projection $B / a B \twoheadrightarrow B / J$ is a surjective $A$-module homomorphism, so $\ell_A(B / J) \le \ell_A(B / a B)$ by Lemma 1.1 of `ref-ca#overring-lengths`.
3. By Theorem 4.2 of `ref-ca#overring-lengths`, the quotient $B / a B$ has finite length as an $A$-module and satisfies $\ell_A(B / a B) \le d \cdot \ell_A(A / a A)$.
4. Combining Steps 2 and 3 gives $\ell_A(B / J) \le d \cdot \ell_A(A / a A) < \infty$. Since every $B$-submodule of $B/J$ is in particular an $A$-submodule, $B/J$ satisfies the descending chain condition on ideals and is therefore an Artinian ring.
5. Let $\mathfrak{q}_1, \dots, \mathfrak{q}_r$ be distinct prime ideals of $B$ containing $J$. Each quotient $B / \mathfrak{q}_i$ is an Artinian integral domain: for any nonzero $x \in B/\mathfrak{q}_i$, the descending chain $(x) \supseteq (x^2) \supseteq \dots$ stabilizes at $x^k = x^{k+1} y$ for some $k \ge 1$ and $y$, and cancellation yields $x y = 1$, so $B/\mathfrak{q}_i$ is a field. Thus $\mathfrak{q}_1/J, \dots, \mathfrak{q}_r/J$ are distinct maximal ideals of $B/J$ and hence pairwise comaximal.
6. By the Chinese remainder theorem, the diagonal map $B / J \to \prod_{i=1}^r B / \mathfrak{q}_i$ is a surjective ring homomorphism (hence a surjective $A$-module homomorphism). Each $B / \mathfrak{q}_i$ is nonzero and therefore has $A$-module length at least $1$. Applying Lemma 1.1 of `ref-ca#overring-lengths` repeatedly yields $r \le \sum_{i=1}^r \ell_A(B / \mathfrak{q}_i) \le \ell_A(B / J) \le d \cdot \ell_A(A / a A)$.
