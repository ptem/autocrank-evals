+++
title = "Zero duality gap for feasible semidefinite programs with attained primal and dual optima"
kind = "claim"
+++

## Statement

Let $n, m \ge 1$ be integers, let $C, A_1, \dots, A_m \in \mathbb{R}^{n \times n}$ be real symmetric matrices, and let $b \in \mathbb{R}^m$. Consider the primal semidefinite program
$$p^* := \inf\left\{b^T x : x \in \mathbb{R}^m,\; C + \sum_{i=1}^m x_i A_i \succeq 0\right\}$$
and its dual semidefinite program
$$d^* := \sup\left\{-\operatorname{tr}(C Z) : Z \in \mathbb{R}^{n \times n} \text{ symmetric},\; Z \succeq 0,\; \operatorname{tr}(A_i Z) = b_i \text{ for all } 1 \le i \le m\right\}.$$
If both the primal and dual programs are feasible and attain finite optimal values $p^*$ and $d^*$, then strong duality holds: $p^* = d^*$.

## Proof

1. First verify weak duality $d^* \le p^*$: for any primal-feasible $x \in \mathbb{R}^m$ ($S := C + \sum_{i=1}^m x_i A_i \succeq 0$) and any dual-feasible $Z \succeq 0$ ($\operatorname{tr}(A_i Z) = b_i$), the Frobenius inner product of two positive semidefinite matrices is nonnegative, so $0 \le \operatorname{tr}(S Z) = \operatorname{tr}(C Z) + \sum_{i=1}^m x_i \operatorname{tr}(A_i Z) = \operatorname{tr}(C Z) + b^T x$, giving $-\operatorname{tr}(C Z) \le b^T x$ and hence $d^* \le p^*$.
2. To prove $d^* \ge p^*$, define the convex set $\mathcal{K} \subseteq \mathbb{R} \times \mathbb{S}^n$ (where $\mathbb{S}^n$ is the Euclidean space of real symmetric $n \times n$ matrices with inner product $\langle U, V \rangle = \operatorname{tr}(U V)$) by $\mathcal{K} := \left\{\left(b^T x + t,\; C + \sum_{i=1}^m x_i A_i - W\right) : x \in \mathbb{R}^m,\; t \ge 0,\; W \in \mathbb{S}^n,\; W \succeq 0\right\}$.
3. Observe that $(p^* - \varepsilon, 0) \notin \mathcal{K}$ for every $\varepsilon > 0$: if $b^T x + t = p^* - \varepsilon$ with $t \ge 0$ and $C + \sum x_i A_i = W \succeq 0$, then $x$ would be primal-feasible with $b^T x \le p^* - \varepsilon < p^*$, contradicting the definition of $p^*$.
4. Because the positive semidefinite cone $\mathbb{S}^n_+$ and the half-line $\mathbb{R}_{\ge 0}$ are closed convex cones and the primal optimum $p^*$ is attained at some feasible $x^*$, the affine-cone sum $\mathcal{K}$ is a closed convex subset of $\mathbb{R} \times \mathbb{S}^n$.
5. For any fixed $\varepsilon > 0$, strictly separating the point $(p^* - \varepsilon, 0)$ from the closed convex set $\mathcal{K}$ produces a nonzero pair $(\mu, Z) \in \mathbb{R} \times \mathbb{S}^n$ and $\alpha \in \mathbb{R}$ such that $\mu (p^* - \varepsilon) < \alpha \le \mu (b^T x + t) + \operatorname{tr}\!\left(Z\left(C + \sum_{i=1}^m x_i A_i - W\right)\right)$ for all $x \in \mathbb{R}^m$, $t \ge 0$, and $W \succeq 0$.
6. Letting $t \to +\infty$ forces $\mu \ge 0$; varying $W \succeq 0$ over the self-dual cone $\mathbb{S}^n_+$ forces $-Z \succeq 0$, i.e., $\widetilde{Z} := -Z \succeq 0$; varying $x \in \mathbb{R}^m$ freely forces $\mu b_i - \operatorname{tr}(A_i \widetilde{Z}) = 0$ for all $i = 1, \dots, m$.
7. Setting $x = x^*, t = 0, W = C + \sum x_i^* A_i \succeq 0$ shows $\mu (p^* - \varepsilon) < \alpha \le \mu p^*$, forcing $\mu > 0$.
8. Rescaling $\widehat{Z} := \widetilde{Z} / \mu \succeq 0$ yields a dual-feasible matrix satisfying $\operatorname{tr}(A_i \widehat{Z}) = b_i$ and $-\operatorname{tr}(C \widehat{Z}) \ge \alpha / \mu > p^* - \varepsilon$.
9. Thus $d^* > p^* - \varepsilon$ for every $\varepsilon > 0$, giving $d^* \ge p^*$, and combining with step 1 yields $p^* = d^*$.
