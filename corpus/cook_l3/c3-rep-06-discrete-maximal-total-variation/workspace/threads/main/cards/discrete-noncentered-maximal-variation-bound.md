+++
title = "Non-expansiveness of the non-centered discrete maximal operator in total variation"
kind = "claim"
+++

## Statement

Let $f : \mathbb{Z} \to \mathbb{R}$ be a sequence of finite total variation $\operatorname{Var}(f) := \sum_{n \in \mathbb{Z}} |f(n + 1) - f(n)| < \infty$. Define the non-centered discrete maximal function $(\widetilde{M} f)(n) := \sup_{r, s \ge 0} \frac{1}{r + s + 1} \sum_{k = n - r}^{n + s} |f(k)|$ for $n \in \mathbb{Z}$. Then $\operatorname{Var}(\widetilde{M} f) \le \operatorname{Var}(f)$.

## Proof

1. First observe that $f$ is bounded on $\mathbb{Z}$: for every $n \in \mathbb{Z}$, telescoping along the integers between $0$ and $n$ gives $|f(n)| \le |f(0)| + \operatorname{Var}(f) < \infty$, so $g(n) := (\widetilde{M} f)(n)$ is finite for every $n \in \mathbb{Z}$.
2. Because $||f(n + 1)| - |f(n)|| \le |f(n + 1) - f(n)|$ for all $n \in \mathbb{Z}$, we have $\operatorname{Var}(|f|) \le \operatorname{Var}(f)$ while $\widetilde{M}(|f|) = \widetilde{M} f$; replacing $f$ by $|f|$, we may assume $f(n) \ge 0$ for all $n \in \mathbb{Z}$.
3. Note that by definition, $g(n) \ge f(n)$ for every $n \in \mathbb{Z}$ (taking $r = s = 0$), and for any finite integer interval $I = [a, b] \cap \mathbb{Z}$ containing $n$, the average $A(I) := \frac{1}{|I|} \sum_{k \in I} f(k)$ satisfies $A(I) \le g(n)$.
4. Suppose first that $p \in \mathbb{Z}$ is a strict local maximum of $g$ ($g(p) > g(p - 1)$ and $g(p) > g(p + 1)$) at which the supremum $g(p)$ is attained by some finite interval $I \ni p$ ($g(p) = A(I)$).
5. If $|I| \ge 2$, then $I$ must contain at least one neighbor $q \in \{p - 1, p + 1\}$, which forces $g(q) \ge A(I) = g(p)$, contradicting $g(p) > g(q)$; hence $I = \{p\}$ and $g(p) = f(p)$.
6. However, in general the supremum defining $g(p)$ need not be attained on any finite interval (for example $f(n) = 1 - 2^{-|n|}$ has $\operatorname{Var}(f) = 2$ and $g \equiv 1$, unattained everywhere), and $g$ may also exhibit flat plateaus or monotone tails without strict local maxima; a complete proof of $\operatorname{Var}(g) \le \operatorname{Var}(f)$ handling arbitrary finite grids, plateaus, and unattained suprema remains to be given.
