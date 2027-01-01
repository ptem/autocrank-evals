+++
title = "Self-Adjointness and Contraction of Reversible Kernels"
kind = "claim"
deps = []
+++

## Statement
Let $Q$ be any transition kernel on $S$ (not necessarily irreducible) satisfying $\pi(x) Q(x, y) = \pi(y) Q(y, x)$ for all $x, y \in S$. Then $Q$ is self-adjoint on $(\mathbb{R}^S, \langle \cdot, \cdot \rangle_\pi)$ and satisfies $\|Q f\|_{2, \pi} \le \|f\|_{2, \pi}$ for every $f \in \mathbb{R}^S$, so all eigenvalues of $Q$ are real and lie in $[-1, 1]$. Moreover, because $P$ is irreducible, its eigenvalues satisfy $1 = \lambda_1 > \lambda_2 \ge \dots \ge \lambda_N \ge -1$ with unit eigenvector $u_1 = \mathbf{1}$.

## Proof
Self-adjointness is immediate from $\langle Qf, g \rangle_\pi = \sum_{x,y} \pi(x) Q(x, y) f(y) g(x) = \sum_{x,y} \pi(y) Q(y, x) f(y) g(x) = \langle f, Qg \rangle_\pi$. For each $x \in S$, convexity of $t \mapsto t^2$ applied to the probability weights $Q(x, \cdot)$ gives $((Qf)(x))^2 \le \sum_y Q(x, y) f(y)^2$; multiplying by $\pi(x)$ and summing over $x$ yields $\|Qf\|_{2, \pi}^2 \le \sum_y f(y)^2 \sum_x \pi(x) Q(x, y) = \sum_y f(y)^2 \pi(y) = \|f\|_{2, \pi}^2$ (using $\sum_x \pi(x) Q(x, y) = \sum_x \pi(y) Q(y, x) = \pi(y)$). Hence every real eigenvalue $\lambda$ of $Q$ obeys $|\lambda| \le 1$. Clearly $P \mathbf{1} = \mathbf{1}$; if $P f = f$, then $\mathcal{E}(f, f) = 0$ forces $f(x) = f(y)$ whenever $P(x, y) > 0$, so irreducibility of $P$ forces $f$ to be constant, hence $\lambda_1 = 1 > \lambda_2$.
