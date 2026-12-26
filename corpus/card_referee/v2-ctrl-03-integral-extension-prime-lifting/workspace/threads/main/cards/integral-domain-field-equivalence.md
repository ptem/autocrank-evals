+++
title = "Field equivalence for integral extensions of integral domains"
kind = "claim"
+++

## Statement

Let $A \subseteq B$ be an inclusion of integral domains (commutative unital rings with shared $1_A = 1_B \neq 0$ and no nonzero zero-divisors) such that $B$ is integral over $A$.
Then $A$ is a field if and only if $B$ is a field.

## Proof

1. Assume $A$ is a field and let $b \in B \setminus \{0\}$. Choose a monic integral relation $b^n + a_{n-1} b^{n-1} + \dots + a_1 b + a_0 = 0$ ($a_i \in A$) of minimal degree $n \ge 1$.
2. If $a_0 = 0$: for $n = 1$ this gives $b = 0$ (contradiction); for $n \ge 2$, $b(b^{n-1} + a_{n-1} b^{n-2} + \dots + a_1) = 0$ in the integral domain $B$ forces $b^{n-1} + a_{n-1} b^{n-2} + \dots + a_1 = 0$, contradicting minimality of $n$.
3. Thus $a_0 \neq 0$, so $a_0^{-1} \in A \subseteq B$. Setting $u := 1$ if $n = 1$ and $u := b^{n-1} + a_{n-1} b^{n-2} + \dots + a_1$ if $n \ge 2$ gives $b(-a_0^{-1} u) = 1$, so $B$ is a field.
4. Conversely, assume $B$ is a field and let $a \in A \setminus \{0\}$, so $a^{-1} \in B$. Choose a monic relation $(a^{-1})^n + c_{n-1}(a^{-1})^{n-1} + \dots + c_0 = 0$ ($n \ge 1, c_i \in A$).
5. Multiplying by $a^{n-1} \in A$ yields $a^{-1} + c_{n-1} + c_{n-2} a + \dots + c_0 a^{n-1} = 0$ (or $a^{-1} + c_0 = 0$ when $n = 1$), so $a^{-1} \in A$ and $A$ is a field.
