+++
title = "Weighted Poincare inequality on bounded Lipschitz domains for 1 <= p < infinity"
kind = "claim"
+++

## Statement

Let $\Omega \subset \mathbb{R}^n$ ($n \ge 2$) be a bounded, connected open set with Lipschitz boundary (in particular, the Rellich-Kondrachov embedding $W^{1,p}(\Omega) \hookrightarrow L^q(\Omega)$ is compact for $1 \le p < n$ and $1 \le q < \frac{np}{n-p}$, and for $p \ge n$ and all $1 \le q < \infty$).
Let $g \in L^\infty(\Omega)$ be a fixed nonnegative function with $\int_\Omega g(x)\,dx = 1$, and for $u \in L^1(\Omega)$ write $\langle u \rangle_g = \int_\Omega g(x) u(x)\,dx$.
For every $1 \le p < \infty$, there exists a constant $C = C(\Omega, p, g) < \infty$ such that for all $u \in W^{1,p}(\Omega)$, $\|u - \langle u \rangle_g\|_{L^p(\Omega)} \le C \|\nabla u\|_{L^p(\Omega)}$.

## Proof

1. Suppose for contradiction that no such constant $C < \infty$ exists for some $1 \le p < \infty$.
2. Then for every integer $k \ge 1$, there exists a function $u_k \in W^{1,p}(\Omega)$ such that $\|u_k - \langle u_k \rangle_g\|_{L^p(\Omega)} > k \|\nabla u_k\|_{L^p(\Omega)}$.
3. In particular, $\|u_k - \langle u_k \rangle_g\|_{L^p(\Omega)} > 0$. Define the normalized sequence $h_k = \frac{u_k - \langle u_k \rangle_g}{\|u_k - \langle u_k \rangle_g\|_{L^p(\Omega)}} \in W^{1,p}(\Omega)$.
4. Since $\int_\Omega g = 1$, each $h_k$ satisfies $\langle h_k \rangle_g = \frac{\langle u_k \rangle_g - \langle u_k \rangle_g \int_\Omega g}{\|u_k - \langle u_k \rangle_g\|_{L^p(\Omega)}} = 0$.
5. Moreover, $\|h_k\|_{L^p(\Omega)} = 1$ for every $k \ge 1$.
6. Because subtracting a constant does not change the weak gradient, $\nabla h_k = \frac{\nabla u_k}{\|u_k - \langle u_k \rangle_g\|_{L^p(\Omega)}}$.
7. Combining steps 2 and 6 gives $\|\nabla h_k\|_{L^p(\Omega)} < \frac{1}{k}$ for all $k \ge 1$, so $\nabla h_k \to 0$ strongly in $L^p(\Omega; \mathbb{R}^n)$.
8. In particular, the sequence $\{h_k\}_{k \ge 1}$ is uniformly bounded in $L^p(\Omega)$ (with $\|h_k\|_{L^p(\Omega)} = 1$) and uniformly bounded in $W^{1,p}(\Omega)$.
9. By weak sequential compactness of bounded sequences in $L^p(\Omega)$ (reflexivity of $L^p(\Omega)$ and Banach-Alaoglu), there exist a subsequence $\{h_{k_j}\}$ and a function $h \in L^p(\Omega)$ such that $h_{k_j} \rightharpoonup h$ weakly in $L^p(\Omega)$.
10. For any smooth compactly supported test function $\phi \in C_c^\infty(\Omega)$ and each coordinate $1 \le i \le n$, the definition of weak derivative yields $\int_\Omega h_{k_j}(x) \partial_i \phi(x)\,dx = -\int_\Omega (\partial_i h_{k_j})(x) \phi(x)\,dx$.
11. Since $\partial_i \phi \in L^{p'}(\Omega)$ (where $1/p + 1/p' = 1$, with $p' = \infty$ when $p = 1$), weak convergence $h_{k_j} \rightharpoonup h$ in $L^p(\Omega)$ implies that the left-hand side converges to $\int_\Omega h(x) \partial_i \phi(x)\,dx$.
12. On the right-hand side, Holder's inequality gives $\left|\int_\Omega (\partial_i h_{k_j}) \phi\,dx\right| \le \|\nabla h_{k_j}\|_{L^p(\Omega)} \|\phi\|_{L^{p'}(\Omega)} < \frac{1}{k_j}\|\phi\|_{L^{p'}(\Omega)} \to 0$.
13. Passing to the limit $j \to \infty$ gives $\int_\Omega h(x) \partial_i \phi(x)\,dx = 0$ for all $\phi \in C_c^\infty(\Omega)$ and all $i = 1, \dots, n$.
14. Hence $\nabla h = 0$ in the sense of distributions on $\Omega$.
15. Since $\Omega$ is a connected open set, any $L^1_{\mathrm{loc}}(\Omega)$ function with zero distributional gradient equals a constant $c \in \mathbb{R}$ almost everywhere on $\Omega$.
16. Because $g \in L^\infty(\Omega) \subseteq L^{p'}(\Omega)$, weak convergence $h_{k_j} \rightharpoonup h$ in $L^p(\Omega)$ yields $0 = \lim_{j \to \infty} \int_\Omega g(x) h_{k_j}(x)\,dx = \int_\Omega g(x) h(x)\,dx = c \int_\Omega g(x)\,dx = c$.
17. Therefore $h = 0$ almost everywhere on $\Omega$.
18. On the other hand, since $\{h_{k_j}\}$ is bounded in $W^{1,p}(\Omega)$ and $p < \frac{np}{n-p}$ (when $p < n$), the Rellich-Kondrachov compactness theorem ensures that a further subsequence converges strongly in $L^p(\Omega)$ to some limit $\tilde{h} \in L^p(\Omega)$.
19. Because strong convergence in $L^p(\Omega)$ implies weak convergence in $L^p(\Omega)$, uniqueness of weak limits forces $\tilde{h} = h = 0$ almost everywhere.
20. Yet strong convergence in $L^p(\Omega)$ implies $\|\tilde{h}\|_{L^p(\Omega)} = \lim_{j \to \infty} \|h_{k_j}\|_{L^p(\Omega)} = 1$.
21. This contradicts $\tilde{h} = 0$, completing the proof.
