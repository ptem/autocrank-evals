+++
title = "Endpoint increase for functions with everywhere-positive derivative"
kind = "claim"

[[checks]]
id = "check-positive-deriv-sanity"
kind = "sanity"
path = "checks/check-positive-deriv-sanity.py"
desc = "Sanity check verifying f(b) > f(a) on elementary differentiable functions with f' > 0"
+++

## Statement

Let $a < b$ be real numbers, and let $f : [a, b] \to \mathbb{R}$ be differentiable at every point of $[a, b]$ (using one-sided derivatives at the endpoints $a$ and $b$). Suppose that $f'(x) > 0$ for every $x \in [a, b]$. Then $f(b) > f(a)$.

## Proof

1. Because $f$ is differentiable at every point of $[a, b]$, the function $f$ is continuous on the closed and bounded interval $[a, b]$.
2. By hypothesis, the derivative $f' : [a, b] \to \mathbb{R}$ is defined at every point of $[a, b]$ and satisfies $f'(x) > 0$ for all $x \in [a, b]$.
3. The domain $[a, b]$ is a nonempty compact subset of $\mathbb{R}$.
4. Because every continuous function on a compact interval is bounded and attains its extrema, we examine the minimum of $f'$ on $[a, b]$.
5. By the extreme value theorem on the compact interval $[a, b]$, the derivative $f'$ attains its global minimum value $m := \min_{x \in [a, b]} f'(x)$ at some point $x_* \in [a, b]$.
6. Since $f'(x_*) > 0$ by hypothesis, we have $m > 0$ and $f'(x) \ge m$ for every $x \in [a, b]$.
7. Define the set $S := \{t \in [a, b] : f(x) - f(a) \ge \frac{m}{2}(x - a) \text{ for all } x \in [a, t]\}$.
8. At $t = a$, the sole point $x = a$ satisfies $f(a) - f(a) = 0 = \frac{m}{2}(a - a)$, so $a \in S$ and $S$ is nonempty.
9. Because $S \subseteq [a, b]$ is bounded above by $b$, its supremum $s := \sup S$ exists and satisfies $a \le s \le b$.
10. For every $x \in [a, s)$, the definition of supremum provides $t \in S$ with $x \le t \le s$, so $f(x) - f(a) \ge \frac{m}{2}(x - a)$.
11. If $s > a$, letting $x \to s^-$ in Step 10 and using continuity of $f$ at $s$ yields $f(s) - f(a) \ge \frac{m}{2}(s - a)$ (which also holds trivially if $s = a$), so $s \in S$.
12. Suppose for contradiction that $s < b$.
13. Since $f'(s) \ge m > \frac{m}{2}$ by Step 6, the definition of the right-hand derivative at $s$ yields $\delta > 0$ with $s + \delta \le b$ such that $\frac{f(x) - f(s)}{x - s} > \frac{m}{2}$ for all $x \in (s, s + \delta)$.
14. Multiplying by $x - s > 0$ gives $f(x) - f(s) > \frac{m}{2}(x - s)$ for all $x \in (s, s + \delta)$.
15. Adding the inequality $f(s) - f(a) \ge \frac{m}{2}(s - a)$ from Step 11 yields $f(x) - f(a) > \frac{m}{2}(x - a)$ for every $x \in (s, s + \delta)$.
16. Together with $s \in S$, this shows that $f(x) - f(a) \ge \frac{m}{2}(x - a)$ for every $x \in [a, s + \frac{\delta}{2}]$, hence $s + \frac{\delta}{2} \in S$, contradicting $s = \sup S$.
17. Therefore $s = b$, so $b \in S$ by Step 11.
18. Evaluating the defining inequality of $S$ at $x = b$ gives $f(b) - f(a) \ge \frac{m}{2}(b - a) > 0$, hence $f(b) > f(a)$.
