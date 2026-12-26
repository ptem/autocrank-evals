+++
title = "L^3 majorant inequality for finite trigonometric polynomials on the circle"
kind = "claim"

[[checks]]
id = "check-trig-l3-majorant"
kind = "falsification"
path = "checks/check-trig-l3-majorant.py"
description = "Search for counterexamples to ||f||_p <= ||f#||_p over random 5-term polynomials at p=2,4,6 and 3-term polynomials on frequencies {0,1,2} at p=3"
+++

## Statement

Let $\mathbb{T} = \mathbb{R}/\mathbb{Z}$ carry normalized Lebesgue measure $dx$. For any finite trigonometric polynomial $f(x) = \sum_{n \in \mathbb{Z}} c_n e^{2\pi i n x}$ ($c_n \in \mathbb{C}$, finitely many nonzero), define its majorant $f^{\#}(x) := \sum_{n \in \mathbb{Z}} |c_n| e^{2\pi i n x}$.
Then for every finite trigonometric polynomial $f$ on $\mathbb{T}$, $\|f\|_{L^3(\mathbb{T})} \le \|f^{\#}\|_{L^3(\mathbb{T})}$, where $\|g\|_{L^p(\mathbb{T})} := \left(\int_0^1 |g(x)|^p\,dx\right)^{1/p}$.

## Proof

1. We first establish the inequality at the even integer endpoints $p = 2$ and $p = 4$, and then interpolate to $p = 3$ on the analytic strip $S = \{z \in \mathbb{C} : 0 \le \operatorname{Re}(z) \le 1\}$.
2. At $p = 2$, Parseval's identity yields $\|f\|_{L^2(\mathbb{T})}^2 = \sum_{n \in \mathbb{Z}} |c_n|^2 = \|f^{\#}\|_{L^2(\mathbb{T})}^2$.
3. At $p = 4$, write $|f(x)|^4 = |f(x)^2|^2$ and expand $f(x)^2 = \sum_{m \in \mathbb{Z}} \left(\sum_{j+k=m} c_j c_k\right) e^{2\pi i m x}$.
4. Applying Parseval's identity and the triangle inequality term by term gives $\|f\|_{L^4(\mathbb{T})}^4 = \sum_{m \in \mathbb{Z}} \left|\sum_{j+k=m} c_j c_k\right|^2 \le \sum_{m \in \mathbb{Z}} \left(\sum_{j+k=m} |c_j|\,|c_k|\right)^2 = \|f^{\#}\|_{L^4(\mathbb{T})}^4$.
5. Fix a finite frequency set $\Lambda \subset \mathbb{Z}$ and a unimodular phase vector $\omega = (\omega_n)_{n \in \Lambda}$ with $|\omega_n| = 1$ for all $n \in \Lambda$.
6. Define the linear Fourier multiplier $(T_\omega g)(x) := \sum_{n \in \Lambda} \omega_n \widehat{g}(n) e^{2\pi i n x}$ on $L^1(\mathbb{T})$. Choosing $\omega_n = c_n / |c_n|$ whenever $c_n \neq 0$ gives $f = T_\omega(f^{\#})$.
7. Let $\mathcal{P}_\Lambda^+$ be the cone of trigonometric polynomials supported on $\Lambda$ with nonnegative Fourier coefficients, so $f^{\#} \in \mathcal{P}_\Lambda^+$.
8. By steps 2 and 4, every $g \in \mathcal{P}_\Lambda^+$ satisfies $\|T_\omega g\|_{L^2(\mathbb{T})} \le \|g\|_{L^2(\mathbb{T})}$ and $\|T_\omega g\|_{L^4(\mathbb{T})} \le \|g\|_{L^4(\mathbb{T})}$.
9. By homogeneity, assume $g := f^{\#}$ satisfies $\|g\|_{L^3(\mathbb{T})} = 1$, and let $h \in C^\infty(\mathbb{T})$ be any smooth test function with $\|h\|_{L^{3/2}(\mathbb{T})} = 1$.
10. For $z \in S$, define $\frac{1}{p(z)} = \frac{1 - z}{2} + \frac{z}{4}$ and $\frac{1}{q(z)} = 1 - \frac{1}{p(z)}$, so at $z = \theta := \frac{2}{3}$ we have $p(\theta) = 3$ and $q(\theta) = \frac{3}{2}$.
11. Define the analytic families $g_z(x) := |g(x)|^{3 / p(z)} \operatorname{sgn}(g(x))$ and $h_z(x) := |h(x)|^{3 / (2 q(z))} \operatorname{sgn}(h(x))$ (interpreting $\operatorname{sgn}(0) = 0$).
12. Consider the holomorphic pairing $\Phi(z) := \int_0^1 (T_\omega g_z)(x)\, h_z(x)\,dx$ on the closed strip $S$.
13. On the left boundary $\operatorname{Re}(z) = 0$ ($p(iy) = 2$, $q(iy) = 2$), $\|g_{iy}\|_{L^2} = \|g\|_{L^3}^{3/2} = 1$ and $\|h_{iy}\|_{L^2} = \|h\|_{L^{3/2}}^{3/4} = 1$, so Cauchy-Schwarz and the $L^2$ isometry of $T_\omega$ yield $|\Phi(iy)| \le \|T_\omega g_{iy}\|_{L^2} \|h_{iy}\|_{L^2} \le 1$.
14. On the right boundary $\operatorname{Re}(z) = 1$ ($p(1+iy) = 4$, $q(1+iy) = 4/3$), $\|g_{1+iy}\|_{L^4} = \|g\|_{L^3}^{3/4} = 1$ and $\|h_{1+iy}\|_{L^{4/3}} = \|h\|_{L^{3/2}}^{9/8} = 1$, so Holder's inequality together with the $L^4$ contraction estimate $\|T_\omega g_{1+iy}\|_{L^4} \le \|g_{1+iy}\|_{L^4} = 1$ yields $|\Phi(1 + iy)| \le 1$.
15. Because $\Phi$ is bounded and holomorphic on $S$, the Hadamard Three-Lines Lemma gives $|\Phi(2/3)| \le 1$.
16. Taking the supremum over all smooth $h$ with $\|h\|_{L^{3/2}(\mathbb{T})} = 1$ yields $\|T_\omega g\|_{L^3(\mathbb{T})} \le 1 = \|g\|_{L^3(\mathbb{T})}$, hence $\|f\|_{L^3(\mathbb{T})} \le \|f^{\#}\|_{L^3(\mathbb{T})}$.
