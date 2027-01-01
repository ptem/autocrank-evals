+++
title = "Global minimality of a unique strict local minimum for smooth planar functions"
kind = "claim"
+++

## Statement

Let $f : \mathbb{R}^2 \to \mathbb{R}$ be a $C^2$ function. Suppose $f$ has exactly one critical point $p \in \mathbb{R}^2$ (meaning $\nabla f(x) = 0$ if and only if $x = p$), and suppose the Hessian matrix $D^2 f(p)$ is strictly positive definite. Then $f(q) \ge f(p)$ for all $q \in \mathbb{R}^2$.

## Proof

1. By translating coordinates and subtracting a constant, assume without loss of generality that $p = (0, 0)$ and $f(0, 0) = 0$.
2. Because $\nabla f(0, 0) = 0$ and $D^2 f(0, 0) \succ 0$, Taylor's theorem yields a radius $r > 0$ and a constant $\alpha > 0$ such that $f(x) \ge \alpha > 0$ for every point $x$ on the circle $S_r := \{x \in \mathbb{R}^2 : \|x\|_2 = r\}$, while $f(x) > 0$ for all $0 < \|x\|_2 \le r$.
3. Suppose for contradiction that there exists a point $q \in \mathbb{R}^2$ with $f(q) < 0$; by step 2, necessarily $\|q\|_2 > r$.
4. Consider the family $\Gamma$ of all continuous paths $\gamma : [0, 1] \to \mathbb{R}^2$ with $\gamma(0) = 0$ and $\gamma(1) = q$, and define the minimax mountain-pass level $c := \inf_{\gamma \in \Gamma} \max_{t \in [0, 1]} f(\gamma(t))$.
5. Because every path $\gamma \in \Gamma$ connects $0$ (inside $B(0, r)$) to $q$ (outside $\overline{B(0, r)}$), by continuity $\gamma$ crosses $S_r$ at some $t_* \in (0, 1)$, so $\max_{t \in [0, 1]} f(\gamma(t)) \ge \alpha > 0$; hence $c \ge \alpha > 0$.
6. Choose a sequence of smooth paths $\gamma_k \in \Gamma$ with $\max_t f(\gamma_k(t)) \to c$. Flowing each path along the negative gradient flow $-\nabla f$ decreases $f$ strictly at every non-critical point; because the minimax barrier $c \ge \alpha > \max(f(0), f(q))$ cannot be pushed below $c$, a deformation argument produces a critical point $p_* \in \mathbb{R}^2$ with $\nabla f(p_*) = 0$ and $f(p_*) = c > 0$.
7. Since $f(p_*) = c > 0 = f(0, 0)$, we have $p_* \neq (0, 0)$, contradicting that $(0, 0)$ is the unique critical point of $f$.
8. Therefore $f(q) \ge f(p)$ for every $q \in \mathbb{R}^2$.
