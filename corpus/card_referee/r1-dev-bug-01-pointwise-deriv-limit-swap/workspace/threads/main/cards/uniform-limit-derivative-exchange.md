+++
title = "Pointwise derivative limit under uniform convergence of functions"
kind = "claim"
+++

## Statement

Let $(f_n)_{n \ge 1}$ be a sequence of differentiable functions $f_n : [-1, 1] \to \mathbb{R}$ that converges uniformly on $[-1, 1]$ to a differentiable function $f : [-1, 1] \to \mathbb{R}$. Suppose that for every $x \in [-1, 1]$, the pointwise limit $g(x) := \lim_{n \to \infty} f_n'(x)$ exists in $\mathbb{R}$. Then $f'(x) = g(x)$ for every $x \in [-1, 1]$.

## Proof

1. Fix an arbitrary point $x_0 \in [-1, 1]$.
2. For every $x \in [-1, 1] \setminus \{x_0\}$ and every integer $n \ge 1$, define the difference quotients $D_n(x) := \frac{f_n(x) - f_n(x_0)}{x - x_0}$ and $D(x) := \frac{f(x) - f(x_0)}{x - x_0}$.
3. Let $M_n := \sup_{t \in [-1, 1]} |f_n(t) - f(t)|$; by uniform convergence of $(f_n)$ to $f$ on $[-1, 1]$, we have $\lim_{n \to \infty} M_n = 0$.
4. For any fixed $x \in [-1, 1] \setminus \{x_0\}$ and every $n \ge 1$, the triangle inequality yields $|f_n(x) - f(x)| + |f_n(x_0) - f(x_0)| \le 2 M_n$.
5. Dividing by $|x - x_0| > 0$ gives $|D_n(x) - D(x)| = \frac{|(f_n(x) - f(x)) - (f_n(x_0) - f(x_0))|}{|x - x_0|} \le \frac{2 M_n}{|x - x_0|}$.
6. Since $x \neq x_0$ is fixed and $M_n \to 0$ as $n \to \infty$, the right-hand side converges to $0$.
7. Therefore $\lim_{n \to \infty} D_n(x) = D(x)$ for every $x \in [-1, 1] \setminus \{x_0\}$.
8. Because $f$ is differentiable at $x_0$, we have $f'(x_0) = \lim_{x \to x_0} D(x)$ (with $x \in [-1, 1] \setminus \{x_0\}$).
9. Substituting Step 7 into Step 8 yields the iterated limit $f'(x_0) = \lim_{x \to x_0} \lim_{n \to \infty} D_n(x)$.
10. On the other hand, for each fixed integer $n \ge 1$, differentiability of $f_n$ at $x_0$ gives $\lim_{x \to x_0} D_n(x) = f_n'(x_0)$.
11. By hypothesis, the outer limit $\lim_{n \to \infty} f_n'(x_0) = g(x_0)$ exists as a finite real number.
12. Since uniform convergence of $(f_n)$ on $[-1, 1]$ together with the existence of both inner limits permits interchanging the two limits $\lim_{x \to x_0}$ and $\lim_{n \to \infty}$ on $D_n(x)$, we obtain $\lim_{x \to x_0} \lim_{n \to \infty} D_n(x) = \lim_{n \to \infty} \lim_{x \to x_0} D_n(x)$.
13. Combining Step 9 with Step 12 gives $f'(x_0) = \lim_{n \to \infty} \left(\lim_{x \to x_0} D_n(x)\right)$.
14. Substituting Step 10 inside the limit yields $f'(x_0) = \lim_{n \to \infty} f_n'(x_0)$.
15. Applying Step 11 immediately gives $f'(x_0) = g(x_0)$.
16. The argument applies without change at the endpoints $x_0 = \pm 1$ using one-sided difference quotients inside $[-1, 1]$.
17. Because $x_0 \in [-1, 1]$ was chosen arbitrarily, we conclude that $f'(x) = g(x)$ for every $x \in [-1, 1]$.
