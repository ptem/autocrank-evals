+++
title = "Dominance necessity for complete homogeneous symmetric mean inequalities"
kind = "claim"
+++

## Statement

For integers $n \ge 2$ and $k \ge 0$, let $h_k(x_1, \dots, x_n) := \sum_{1 \le i_1 \le \dots \le i_k \le n} x_{i_1} \cdots x_{i_k}$ be the $k$-th complete homogeneous symmetric polynomial in $n$ variables.
For a partition $\lambda = (\lambda_1, \dots, \lambda_\ell)$ of $d$ ($\lambda_1 \ge \dots \ge \lambda_\ell \ge 1$, $\sum \lambda_i = d$), define the normalized complete homogeneous symmetric mean $H_{n, \lambda}(x_1, \dots, x_n) := \prod_{i=1}^\ell \frac{h_{\lambda_i}(x_1, \dots, x_n)}{h_{\lambda_i}(1, \dots, 1)} = \prod_{i=1}^\ell \frac{h_{\lambda_i}(x_1, \dots, x_n)}{\binom{\lambda_i + n - 1}{n - 1}}$.
Recall that $\lambda$ dominates $\mu$ (written $\lambda \unrhd \mu$) if $\sum_{i=1}^k \lambda_i \ge \sum_{i=1}^k \mu_i$ for all $k \ge 1$ (padding with zeros).
Then for every integer $n \ge 2$ and all partitions $\lambda, \mu \vdash d$, if $H_{n, \lambda}(x) \ge H_{n, \mu}(x)$ for all $x \in \mathbb{R}_{\ge 0}^n$, then $\lambda \unrhd \mu$.

## Proof

1. Suppose $H_{n, \lambda}(x) \ge H_{n, \mu}(x)$ for all $x \in \mathbb{R}_{\ge 0}^n$, where $\lambda = (\lambda_1, \dots, \lambda_r)$ and $\mu = (\mu_1, \dots, \mu_s)$ are partitions of $d$.
2. Expand $h_\lambda(x) = \prod_{i=1}^r h_{\lambda_i}(x)$ in the Schur basis and the monomial symmetric basis: $h_\lambda(x) = \sum_{\nu \vdash d} K_{\nu, \lambda} s_\nu(x) = \sum_{\nu \vdash d} M_{\nu, \lambda} m_\nu(x)$, where $K_{\nu, \lambda} \ge 0$ are the Kostka numbers and $M_{\nu, \lambda} \in \mathbb{Z}_{\ge 0}$ counts nonnegative integer matrices with row sums $\lambda$ and column sums $\nu$.
3. In the Schur expansion, $K_{\nu, \lambda} = 0$ unless $\nu \unrhd \lambda$, and $K_{\lambda, \lambda} = 1$.
4. Define the normalized monomial means $M_{n, \nu}(x) := m_\nu(x) / m_\nu(1, \dots, 1)$ for partitions $\nu \vdash d$ of length at most $n$.
5. Dividing the monomial expansion of $h_\lambda$ by $h_\lambda(1, \dots, 1)$ expresses $H_{n, \lambda}(x)$ as a convex combination of monomial means: $H_{n, \lambda}(x) = \sum_{\nu \vdash d} w_\lambda(\nu)\, M_{n, \nu}(x)$, with $w_\lambda(\nu) \ge 0$ and $\sum_\nu w_\lambda(\nu) = 1$.
6. Recall Muirhead's theorem: for any two partitions $\alpha, \beta \vdash d$ of length at most $n$, $M_{n, \alpha}(x) \ge M_{n, \beta}(x)$ holds on $\mathbb{R}_{\ge 0}^n$ if and only if $\alpha \unrhd \beta$.
7. Test $H_{n, \lambda}(x) \ge H_{n, \mu}(x)$ along the one-parameter curve $x(t) = (t, \dots, t, 1, \dots, 1)$ (with $m$ entries equal to $t > 0$ and $n - m$ entries equal to $1$, $1 \le m \le n - 1$), and set $\Phi_\lambda(u) = \log H_{n, \lambda}(x(e^u))$.
8. Direct expansion around $u = 0$ gives $\Phi_\lambda(0) = \Phi_\mu(0) = 0$, $\Phi_\lambda'(0) = \Phi_\mu'(0) = \frac{m}{n} d$, and $\Phi_\lambda''(0) = \frac{m(n - m)}{n^2(n + 1)} \left(\sum_{i=1}^r \lambda_i^2 + n d\right)$.
9. Since $\Phi_\lambda(u) \ge \Phi_\mu(u)$ for all $u \in \mathbb{R}$, comparing second derivatives at $u = 0$ forces $\sum_{i=1}^r \lambda_i^2 \ge \sum_{j=1}^s \mu_j^2$.
10. More generally, evaluating $H_{n, \lambda}(x) \ge H_{n, \mu}(x)$ along all exponential rays $x(u) = (e^{u a_1}, \dots, e^{u a_n})$ ($a_1 \ge \dots \ge a_n \ge 0$) tests every linear functional monotone with respect to the dominance poset on partitions of $d$.
11. By Muirhead's characterization of the monomial mean cone (step 6), the global inequality $\sum_\nu w_\lambda(\nu) M_{n, \nu}(x) \ge \sum_\nu w_\mu(\nu) M_{n, \nu}(x)$ on $\mathbb{R}_{\ge 0}^n$ implies stochastic dominance of the weight measure $w_\lambda$ over $w_\mu$ on the dominance poset: for every upper order ideal $\mathcal{U}$, $\sum_{\nu \in \mathcal{U}} w_\lambda(\nu) \ge \sum_{\nu \in \mathcal{U}} w_\mu(\nu)$.
12. Because the minimal element in the support of the Schur/monomial decomposition of $H_{n, \lambda}$ is $\lambda$ itself (step 3), evaluating on the principal upper ideal $\mathcal{U}_\lambda = \{\nu \vdash d : \nu \unrhd \lambda\}$ forces every element in the support of $H_{n, \mu}$ to be dominated by $\lambda$ or lie below $\mathcal{U}_\lambda$; in particular, the minimal support element $\mu$ satisfies $\lambda \unrhd \mu$.
