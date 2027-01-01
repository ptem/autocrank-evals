+++
title = "Uniqueness of idempotent lifts in finite algebras over Jacobson-radical pairs"
kind = "claim"
deps = ["monic-factorization-pair-def"]
+++

## Statement

Let $A$ be a commutative ring with $1$, let $I \subseteq \operatorname{Jac}(A)$ be an ideal, and let $B$ be a commutative finite $A$-algebra (i.e., finitely generated as an $A$-module).
1. One has $I B \subseteq \operatorname{Jac}(B)$.
2. The canonical reduction map $\operatorname{Idem}(B) \to \operatorname{Idem}(B / I B)$ is injective.

## Proof

1. For part (1), let $\mathfrak{n} \subset B$ be an arbitrary maximal ideal of $B$; we must show $I B \subseteq \mathfrak{n}$.
2. Because $B$ is a finitely generated $A$-module, the quotient field $B / \mathfrak{n}$ is a finitely generated $A / \mathfrak{p}$-module where $\mathfrak{p} := \mathfrak{n} \cap A$ is a prime ideal of $A$ (hence $A / \mathfrak{p} \hookrightarrow B / \mathfrak{n}$ is an integral extension of integral domains).
3. In an integral extension of integral domains $D \hookrightarrow K$ where $K$ is a field, $D$ is also a field: for any nonzero $d \in D$, its inverse $d^{-1} \in K$ satisfies an integral equation $d^{-r} + c_{r-1} d^{-(r-1)} + \dots + c_0 = 0$ ($c_j \in D$), and multiplying by $d^{r-1}$ gives $d^{-1} = -(c_{r-1} + c_{r-2} d + \dots + c_0 d^{r-1}) \in D$.
4. Thus $A / \mathfrak{p}$ is a field, so $\mathfrak{p} = \mathfrak{n} \cap A$ is a maximal ideal of $A$.
5. Because $I \subseteq \operatorname{Jac}(A)$, we have $I \subseteq \mathfrak{p} \subseteq \mathfrak{n}$, hence $I B \subseteq \mathfrak{n}$; intersecting over all maximal ideals $\mathfrak{n}$ of $B$ yields $I B \subseteq \operatorname{Jac}(B)$.
6. For part (2), let $e_1, e_2 \in \operatorname{Idem}(B)$ satisfy $e_1 \equiv e_2 \pmod{I B}$, and set $x := e_1 - e_2 \in I B$.
7. Using $e_1^2 = e_1$, $e_2^2 = e_2$, and commutativity of $B$, expand $x^2 = e_1 + e_2 - 2 e_1 e_2$ and multiply by $x = e_1 - e_2$: $x^3 = (e_1 + e_2 - 2 e_1 e_2)(e_1 - e_2) = e_1 - e_2 + 2 e_1 e_2 - 2 e_1 e_2 = e_1 - e_2 = x.$
8. Rearranging gives $x(1 - x^2) = 0$ in $B$.
9. Because $x \in I B \subseteq \operatorname{Jac}(B)$ (part 1), we also have $-x^2 \in \operatorname{Jac}(B)$, so $1 - x^2$ is a unit in $B$.
10. Multiplying $x(1 - x^2) = 0$ by $(1 - x^2)^{-1}$ forces $x = 0$, i.e., $e_1 = e_2$.
