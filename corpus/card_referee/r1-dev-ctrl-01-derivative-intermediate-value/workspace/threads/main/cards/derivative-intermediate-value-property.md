+++
title = "Intermediate value property for everywhere-differentiable functions"
kind = "claim"
+++

## Statement

Let $a < b$ be real numbers, and let $f : [a, b] \to \mathbb{R}$ be differentiable at every point of $[a, b]$ (using the right-hand derivative at $a$ and the left-hand derivative at $b$, without assuming continuity of $f'$). If $\gamma \in \mathbb{R}$ satisfies $f'(a) < \gamma < f'(b)$, then there exists $c \in (a, b)$ such that $f'(c) = \gamma$.

## Proof

1. Define the auxiliary function $g : [a, b] \to \mathbb{R}$ by $g(x) := f(x) - \gamma x$ for all $x \in [a, b]$.
2. Because $f$ and $x \mapsto \gamma x$ are differentiable at every point of $[a, b]$, the function $g$ is differentiable on $[a, b]$ with $g'(x) = f'(x) - \gamma$.
3. Since differentiability at every point implies continuity at every point, $g$ is continuous on the closed and bounded interval $[a, b]$.
4. By the extreme value theorem applied to the continuous function $g$ on compact $[a, b]$, there exists $c \in [a, b]$ such that $g(c) \le g(x)$ for all $x \in [a, b]$.
5. At the left endpoint $a$, the hypothesis $f'(a) < \gamma$ yields $g'(a) = f'(a) - \gamma < 0$.
6. By definition of the right-hand derivative $g'(a) = \lim_{x \to a^+} \frac{g(x) - g(a)}{x - a} < 0$, taking $\varepsilon_1 := -g'(a)/2 > 0$ gives $\delta_1 > 0$ such that $\frac{g(x) - g(a)}{x - a} < g'(a) + \varepsilon_1 = \frac{g'(a)}{2} < 0$ for all $x \in (a, \min(b, a + \delta_1))$.
7. Choose $x_1 := a + \frac{1}{2}\min(b - a, \delta_1) \in (a, b)$; since $x_1 - a > 0$, multiplying Step 6 by $x_1 - a$ gives $g(x_1) - g(a) < 0$, so $g(x_1) < g(a)$.
8. Consequently $g$ does not attain its global minimum on $[a, b]$ at $a$, which proves $c \neq a$.
9. At the right endpoint $b$, the hypothesis $\gamma < f'(b)$ yields $g'(b) = f'(b) - \gamma > 0$.
10. By definition of the left-hand derivative $g'(b) = \lim_{x \to b^-} \frac{g(x) - g(b)}{x - b} > 0$, taking $\varepsilon_2 := g'(b)/2 > 0$ gives $\delta_2 > 0$ such that $\frac{g(x) - g(b)}{x - b} > g'(b) - \varepsilon_2 = \frac{g'(b)}{2} > 0$ for all $x \in (\max(a, b - \delta_2), b)$.
11. Choose $x_2 := b - \frac{1}{2}\min(b - a, \delta_2) \in (a, b)$; since $x_2 - b < 0$, multiplying Step 10 by the negative number $x_2 - b$ reverses the inequality and gives $g(x_2) - g(b) < 0$, so $g(x_2) < g(b)$.
12. Consequently $g$ does not attain its global minimum on $[a, b]$ at $b$, which proves $c \neq b$.
13. Combining Steps 4, 8, and 12 shows that $c$ belongs to the open interval $(a, b)$.
14. Let $r := \min(c - a, b - c) > 0$; for every $h \in (0, r)$, we have $c + h \in (a, b)$ and $g(c + h) - g(c) \ge 0$, so $\frac{g(c + h) - g(c)}{h} \ge 0$.
15. Taking the limit as $h \to 0^+$ yields $g'(c) \ge 0$.
16. Similarly, for every $h \in (-r, 0)$, we have $c + h \in (a, b)$ and $g(c + h) - g(c) \ge 0$ while $h < 0$, so $\frac{g(c + h) - g(c)}{h} \le 0$.
17. Taking the limit as $h \to 0^-$ yields $g'(c) \le 0$, and combining Steps 15 and 17 forces $g'(c) = 0$, hence $f'(c) = \gamma$.
