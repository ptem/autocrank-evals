+++
title = "Sumset-difference multiplicative triangle inequality in abelian groups"
kind = "claim"
+++

## Statement

Let $(G, +)$ be an abelian group and let $X, U, V \subseteq G$ be finite nonempty subsets.
Then $|X|\,|U - V| \le |X + U|\,|X + V|$, where $S + T := \{s + t : s \in S, t \in T\}$ and $S - T := \{s - t : s \in S, t \in T\}$.

## Proof

1. For each element $w \in U - V$, choose and fix one representation $w = u(w) - v(w)$ with $u(w) \in U$ and $v(w) \in V$.
2. Define a map $\Psi : X \times (U - V) \to (X + U) \times (X + V)$ by $\Psi(x, w) := (x + u(w), x + v(w))$.
3. Clearly $x + u(w) \in X + U$ and $x + v(w) \in X + V$ for every $(x, w) \in X \times (U - V)$, so $\Psi$ is well defined.
4. Suppose $\Psi(x_1, w_1) = \Psi(x_2, w_2)$ for $(x_1, w_1), (x_2, w_2) \in X \times (U - V)$.
5. Then $x_1 + u(w_1) = x_2 + u(w_2)$ and $x_1 + v(w_1) = x_2 + v(w_2)$.
6. Subtracting the second equation from the first in the abelian group $(G, +)$ yields $w_1 = u(w_1) - v(w_1) = (x_1 + u(w_1)) - (x_1 + v(w_1)) = (x_2 + u(w_2)) - (x_2 + v(w_2)) = u(w_2) - v(w_2) = w_2$.
7. Because $w_1 = w_2$, the chosen representatives satisfy $u(w_1) = u(w_2)$, and canceling $u(w_1)$ from $x_1 + u(w_1) = x_2 + u(w_2)$ gives $x_1 = x_2$.
8. Therefore $\Psi$ is injective, whence $|X|\,|U - V| = |X \times (U - V)| \le |(X + U) \times (X + V)| = |X + U|\,|X + V|$.
