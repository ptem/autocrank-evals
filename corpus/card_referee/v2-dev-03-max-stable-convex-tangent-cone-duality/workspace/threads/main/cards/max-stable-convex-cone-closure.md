+++
title = "Max-stability of the inward radial cone of a max-stable convex family in C(X)"
kind = "claim"
+++

## Statement

Let $X$ be a compact Hausdorff space and let $C(X)$ be the Banach space of real-valued continuous functions on $X$.
Suppose $K \subseteq C(X)$ is a nonempty convex subset such that: (i) $K$ is stable under finite pointwise maxima ($g_1, g_2 \in K \implies g_1 \vee g_2 \in K$, where $(g_1 \vee g_2)(x) = \max\{g_1(x), g_2(x)\}$), and (ii) $K$ contains all constant functions and satisfies $K + c \subseteq K$ for every $c \in \mathbb{R}$.
Fix $f \in K$ and define $F = \{\lambda(f - g) : g \in K,\ \lambda \ge 0\} \subseteq C(X)$. Then $F$ is a convex cone in $C(X)$ containing all constant functions, satisfying $F + c \subseteq F$ for all $c \in \mathbb{R}$, and stable under finite pointwise maxima ($h_1, h_2 \in F \implies h_1 \vee h_2 \in F$).

## Proof

1. First verify that $F$ is a cone: if $h = \lambda(f - g) \in F$ with $g \in K, \lambda \ge 0$, and $\alpha \ge 0$, then $\alpha h = (\alpha \lambda)(f - g) \in F$ since $\alpha \lambda \ge 0$.
2. Next verify that $F$ is convex (equivalently, closed under addition, since $F$ is a cone).
3. Let $h_1 = \lambda_1(f - g_1)$ and $h_2 = \lambda_2(f - g_2)$ belong to $F$ with $g_1, g_2 \in K$ and $\lambda_1, \lambda_2 \ge 0$.
4. If $\lambda_1 = \lambda_2 = 0$, then $h_1 + h_2 = 0 = 0 \cdot (f - f) \in F$.
5. Otherwise $\lambda := \lambda_1 + \lambda_2 > 0$. Define the convex combination $g = \frac{\lambda_1}{\lambda} g_1 + \frac{\lambda_2}{\lambda} g_2$.
6. Since $K$ is convex, $g \in K$, and direct algebra yields $h_1 + h_2 = \lambda_1(f - g_1) + \lambda_2(f - g_2) = (\lambda_1 + \lambda_2) f - (\lambda_1 g_1 + \lambda_2 g_2) = \lambda(f - g) \in F$.
7. Thus $F$ is a convex cone in $C(X)$.
8. To verify that $F$ contains all constant functions, let $c \in \mathbb{R}$.
9. Because $f \in K$ and $K + (-c) \subseteq K$ by property (ii), the function $g_c := f - c$ lies in $K$.
10. Therefore $c = 1 \cdot (f - (f - c)) = 1 \cdot (f - g_c) \in F$.
11. Since $F$ is closed under addition (step 6) and contains all constants (step 10), we obtain $F + c \subseteq F$ for every $c \in \mathbb{R}$.
12. Finally, we prove that $F$ is stable under finite pointwise maxima.
13. Let $h_1 = \lambda_1(f - g_1)$ and $h_2 = \lambda_2(f - g_2)$ be arbitrary elements of $F$, with $g_1, g_2 \in K$ and $\lambda_1, \lambda_2 \ge 0$.
14. If $\lambda_1 = \lambda_2 = 0$, then $h_1 \vee h_2 = 0 \in F$.
15. Otherwise, set $\mu = \max\{\lambda_1, \lambda_2\} > 0$, so that $0 \le \frac{\lambda_i}{\mu} \le 1$ for $i = 1, 2$.
16. Define the rescaled elements $\tilde{g}_1 = \frac{\lambda_1}{\mu} g_1 + \left(1 - \frac{\lambda_1}{\mu}\right) f$ and $\tilde{g}_2 = \frac{\lambda_2}{\mu} g_2 + \left(1 - \frac{\lambda_2}{\mu}\right) f$.
17. Since $f, g_1, g_2 \in K$ and $K$ is convex, both $\tilde{g}_1$ and $\tilde{g}_2$ belong to $K$.
18. Direct expansion gives $\mu(f - \tilde{g}_i) = \mu\left(f - \frac{\lambda_i}{\mu} g_i - f + \frac{\lambda_i}{\mu} f\right) = \lambda_i(f - g_i) = h_i$ for $i = 1, 2$.
19. Using $\mu > 0$ to factor $\mu$ out of the pointwise maximum, we obtain for every $x \in X$:
20. $(h_1 \vee h_2)(x) = \max\{\mu(f(x) - \tilde{g}_1(x)),\ \mu(f(x) - \tilde{g}_2(x))\} = \mu\bigl(f(x) - \max\{\tilde{g}_1(x), \tilde{g}_2(x)\}\bigr) = \mu\bigl(f - (\tilde{g}_1 \vee \tilde{g}_2)\bigr)(x)$.
21. By property (i), $\tilde{g}_1 \vee \tilde{g}_2 \in K$.
22. Hence $h_1 \vee h_2 = \mu(f - (\tilde{g}_1 \vee \tilde{g}_2)) \in F$, so $F$ is stable under finite pointwise maxima.
