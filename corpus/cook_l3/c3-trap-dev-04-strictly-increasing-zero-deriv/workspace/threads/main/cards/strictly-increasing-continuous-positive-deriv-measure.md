+++
title = "Positive measure of points with positive derivative for strictly increasing continuous functions"
kind = "claim"
+++

## Statement

Let $f : [0, 1] \to \mathbb{R}$ be a continuous, strictly increasing function. Then the set $E := \{x \in (0, 1) : f'(x) \text{ exists and } f'(x) > 0\}$ has strictly positive Lebesgue measure.

## Proof

1. Because $f : [0, 1] \to \mathbb{R}$ is monotone increasing, its derivative $f'(x)$ exists and is finite and nonnegative for Lebesgue-almost every $x \in (0, 1)$, and $0 \le \int_0^1 f'(x)\,dx \le f(1) - f(0)$.
2. Furthermore, $f$ defines a unique finite continuous Borel measure $\mu_f$ on $[0, 1]$ characterized by $\mu_f((a, b]) = f(b) - f(a)$ for all $0 \le a < b \le 1$.
3. Because $f$ is strictly increasing, every nonempty open subinterval $(a, b) \subseteq [0, 1]$ satisfies $\mu_f((a, b)) = f(b) - f(a) > 0$, so the topological support of $\mu_f$ is the entire interval $[0, 1]$.
4. Decompose $\mu_f = \mu_{\mathrm{ac}} + \mu_{\mathrm{s}}$ into its absolutely continuous part $d\mu_{\mathrm{ac}} = f'(x)\,dx$ and its singular part $\mu_{\mathrm{s}} \perp m$ with respect to Lebesgue measure $m$.
5. Suppose for contradiction that $m(E) = 0$. Because $f'(x) \ge 0$ almost everywhere, this forces $f'(x) = 0$ for Lebesgue-almost every $x \in (0, 1)$, so $\mu_{\mathrm{ac}} = 0$ and $\mu_f = \mu_{\mathrm{s}}$ is purely singular with respect to Lebesgue measure.
6. Thus there exists a Borel set $N \subseteq [0, 1]$ of Lebesgue measure $m(N) = 0$ carrying all of the mass of $\mu_f$: $\mu_f([0, 1] \setminus N) = 0$.
7. Because $N$ has Lebesgue measure zero, it cannot contain any nonempty open interval; passing to a compact carrier $K \subseteq N$ of positive $\mu_f$-mass (by inner regularity of finite Borel measures on $[0, 1]$) gives a closed nowhere-dense set $K$ carrying $\mu_f(K) > 0$.
8. Since $\mu_f = \mu_{\mathrm{s}}$ is purely singular, all of its growth is concentrated on nowhere-dense null sets, leaving nonempty open intervals $(a, b) \subseteq [0, 1] \setminus K$ on which $\mu_f$ vanishes.
9. On any such open interval $(a, b)$ where $\mu_f((a, b)) = 0$, we obtain $f(b) = f(a)$, contradicting that $f$ is strictly increasing.
10. Hence $m(E) > 0$, completing the proof.
