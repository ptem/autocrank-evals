+++
title = "Connectedness of the complement of a Hermitian trace-equality locus in a complex domain"
kind = "claim"
+++

## Statement

Let $n \ge 1$ and $m \ge 1$ be integers, and let $\Omega \subseteq \mathbb{C}^n$ be a nonempty connected open domain. Let $F, G : \Omega \to M_m(\mathbb{C})$ be two holomorphic matrix-valued maps on $\Omega$ such that the real-valued trace difference
$$\Delta(z) := \operatorname{tr}\big(F(z)^* F(z)\big) - \operatorname{tr}\big(G(z)^* G(z)\big)$$
is not identically zero on $\Omega$, where $M^* := \overline{M}^T$ denotes the conjugate transpose of $M \in M_m(\mathbb{C})$. Define the coincidence locus $Z := \{z \in \Omega : \Delta(z) = 0\}$. Then the open complement $\Omega \setminus Z$ is connected and path-connected.

## Proof

1. First recall the connectedness property for proper holomorphic zero loci in $\mathbb{C}^n$: we prove in steps 2 through 30 that if $h : \Omega \to \mathbb{C}$ is a holomorphic function on a connected open set $\Omega \subseteq \mathbb{C}^n$ that is not identically zero on $\Omega$, then $\Omega \setminus h^{-1}(0)$ is path-connected (and hence connected).
2. Let $h : \Omega \to \mathbb{C}$ be holomorphic and not identically zero on the connected open set $\Omega \subseteq \mathbb{C}^n$.
3. First verify that $h$ cannot vanish identically on any nonempty open ball $B(a, r) \subseteq \Omega$.
4. Indeed, let $U_0 \subseteq \Omega$ be the interior of $h^{-1}(0)$, i.e., the set of points $a \in \Omega$ around which $h$ vanishes identically on some open ball $B(a, r) \subseteq \Omega$.
5. Clearly $U_0$ is open in $\Omega$. To see that $U_0$ is also closed in $\Omega$, let $z_* \in \Omega$ lie in the closure of $U_0$ in $\Omega$, and pick $\rho > 0$ with the open polydisk $D(z_*, \rho) := \{z \in \mathbb{C}^n : |z_j - z_{*, j}| < \rho \text{ for all } j\} \subseteq \Omega$.
6. Because $h$ is holomorphic on $D(z_*, \rho)$, it admits a convergent multivariate power series expansion $h(z) = \sum_{\alpha \in \mathbb{Z}_{\ge 0}^n} c_\alpha (z - z_*)^\alpha$ on $D(z_*, \rho)$.
7. Since $z_* \in \overline{U_0}$, there is a point $w \in U_0 \cap D(z_*, \rho)$; on a small neighborhood of $w$ all partial derivatives $\partial^\alpha h$ vanish identically.
8. Considering the one-variable holomorphic restriction $g(\zeta) := h(z_* + \zeta(w - z_*))$ on an open disk containing $[0, 1] \subset \mathbb{C}$ (since $D(z_*, \rho)$ is convex), $g$ vanishes on a neighborhood of $\zeta = 1$, so by the one-variable identity theorem $g \equiv 0$, and more generally every partial derivative $\partial^\alpha h$ vanishes along the segment from $w$ to $z_*$, forcing $c_\alpha = \frac{1}{\alpha!}\partial^\alpha h(z_*) = 0$ for all $\alpha$.
9. Hence $h \equiv 0$ on $D(z_*, \rho)$, so $z_* \in U_0$; thus $U_0$ is both open and closed in the connected set $\Omega$.
10. Because $h$ is not identically zero on $\Omega$, we have $U_0 \neq \Omega$, hence $U_0 = \emptyset$; therefore $\Omega \setminus h^{-1}(0)$ is dense in $\Omega$.
11. Next prove that any open ball $B = B(a, r) \subseteq \Omega$ has path-connected complement $B \setminus h^{-1}(0)$.
12. Fix any two points $p, q \in B \setminus h^{-1}(0)$ with $p \neq q$.
13. Consider the complex affine line $\ell(\zeta) := p + \zeta (q - p)$ ($\zeta \in \mathbb{C}$), and let $V := \{\zeta \in \mathbb{C} : \ell(\zeta) \in B\}$.
14. Because $B$ is a convex open Euclidean ball in $\mathbb{C}^n \cong \mathbb{R}^{2n}$ containing $p = \ell(0)$ and $q = \ell(1)$, the set $V$ is an open convex disk in $\mathbb{C}$ containing the real interval $[0, 1]$.
15. Define the one-variable holomorphic function $\phi : V \to \mathbb{C}$ by $\phi(\zeta) := h(p + \zeta(q - p))$.
16. Because $\phi(0) = h(p) \neq 0$ and $V$ is connected, the one-variable identity theorem guarantees that the zero set $Z_\phi := \{\zeta \in V : \phi(\zeta) = 0\}$ is a discrete, closed subset of $V$ having no accumulation points in $V$.
17. Choose $\delta > 0$ small enough that the closed rectangle $K_\delta := \{\zeta = s + i t : 0 \le s \le 1,\; |t| \le \delta\}$ is contained in the open set $V$.
18. Because $K_\delta$ is compact and $Z_\phi$ is discrete in $V$, the intersection $Z_\phi \cap K_\delta$ is finite.
19. In particular, there are only finitely many imaginary parts $\operatorname{Im}(\zeta)$ among all $\zeta \in Z_\phi \cap K_\delta$, and only finitely many real lines passing through $0$ or $1$ that hit any point of $Z_\phi \cap K_\delta$.
20. Choose $t_0 \in (0, \delta]$ such that no point of $Z_\phi \cap K_\delta$ lies on the horizontal segment $[0, 1] + i t_0$, nor on the two vertical segments $\{0 + i t : 0 \le t \le t_0\}$ and $\{1 + i t : 0 \le t \le t_0\}$ (specifically, since $0, 1 \notin Z_\phi$, pick $\varepsilon_1 > 0$ so $B(0, \varepsilon_1) \cup B(1, \varepsilon_1)$ is disjoint from $Z_\phi$, and choose $t_0 \in (0, \min(\delta, \varepsilon_1))$ avoiding the finitely many nonzero imaginary parts of $Z_\phi \cap K_\delta$).
21. Then the piecewise-linear path $\gamma : [0, 1] \to K_\delta \subset V$ traversing $0 \to i t_0 \to 1 + i t_0 \to 1$ avoids $Z_\phi$ completely.
22. Its image $t \mapsto \ell(\gamma(t))$ is a continuous path inside $B \setminus h^{-1}(0)$ joining $p$ to $q$, proving that $B \setminus h^{-1}(0)$ is path-connected for every open ball $B \subseteq \Omega$.
23. Now let $p, q \in \Omega \setminus h^{-1}(0)$ be arbitrary points in the full domain $\Omega$.
24. Because $\Omega$ is a connected open subset of $\mathbb{C}^n$, it is path-connected, so there is a continuous path $\sigma : [0, 1] \to \Omega$ with $\sigma(0) = p$ and $\sigma(1) = q$.
25. Cover the compact image $\sigma([0, 1]) \subset \Omega$ by finitely many open balls $B_1, B_2, \dots, B_N \subseteq \Omega$ chained so that $p \in B_1$, $q \in B_N$, and $B_k \cap B_{k+1} \neq \emptyset$ for every $1 \le k \le N - 1$.
26. For each $1 \le k \le N - 1$, the intersection $B_k \cap B_{k+1}$ is a nonempty open subset of $\Omega$; by density of $\Omega \setminus h^{-1}(0)$ from step 10, pick a point $r_k \in (B_k \cap B_{k+1}) \setminus h^{-1}(0)$.
27. Setting $r_0 := p \in B_1 \setminus h^{-1}(0)$ and $r_N := q \in B_N \setminus h^{-1}(0)$, each consecutive pair $r_{k-1}, r_k$ lies in $B_k \setminus h^{-1}(0)$ ($1 \le k \le N$).
28. By step 22, each $B_k \setminus h^{-1}(0)$ is path-connected, providing a continuous path in $B_k \setminus h^{-1}(0) \subseteq \Omega \setminus h^{-1}(0)$ from $r_{k-1}$ to $r_k$.
29. Concatenating these $N$ paths yields a continuous path in $\Omega \setminus h^{-1}(0)$ from $p$ to $q$.
30. Thus $\Omega \setminus h^{-1}(0)$ is path-connected (and hence connected) for every non-identically-zero holomorphic function $h$ on $\Omega$.
31. Now apply this connectedness framework to the trace-difference function $\Delta(z) = \operatorname{tr}(F(z)^* F(z)) - \operatorname{tr}(G(z)^* G(z))$ on $\Omega$.
32. Expand $\Delta(z)$ explicitly in terms of the holomorphic matrix entries $F_{jk}(z)$ and $G_{jk}(z)$ ($1 \le j, k \le m$): $\Delta(z) = \sum_{j=1}^m \sum_{k=1}^m \big(|F_{jk}(z)|^2 - |G_{jk}(z)|^2\big) = \sum_{j=1}^m \sum_{k=1}^m \big(F_{jk}(z) \overline{F_{jk}(z)} - G_{jk}(z) \overline{G_{jk}(z)}\big).$
33. Because each entry $F_{jk}$ and $G_{jk}$ is holomorphic on $\Omega$, each has a convergent power series around every point $a \in \Omega$, so its complex conjugate $\overline{F_{jk}}$ and $\overline{G_{jk}}$ are real-analytic on $\Omega$ (convergent power series in the $2n$ real coordinates $(x_1, y_1, \dots, x_n, y_n)$ where $z_r = x_r + i y_r$).
34. Products and sums of real-analytic functions are real-analytic, so $\Delta : \Omega \to \mathbb{R}$ is real-analytic on $\Omega$ and, by the identity theorem for real-analytic functions on the connected open set $\Omega$, cannot vanish identically on any nonempty open ball $B \subseteq \Omega$ because $\Delta \not\equiv 0$ on $\Omega$.
35. Consequently, the complement $\Omega \setminus Z = \{z \in \Omega : \Delta(z) \neq 0\}$ is open and dense in $\Omega$.
36. Fix an open Euclidean ball $B = B(a, r) \subseteq \Omega$ and any two points $p, q \in B \setminus Z$ with $p \neq q$.
37. As in steps 13–15, consider the complex affine line $\ell(\zeta) = p + \zeta(q - p)$ for $\zeta$ in the open convex disk $V := \{\zeta \in \mathbb{C} : \ell(\zeta) \in B\} \subset \mathbb{C}$, and set $\psi(\zeta) := \Delta(p + \zeta(q - p))$ on $V$.
38. Because $F_{jk} \circ \ell$ and $G_{jk} \circ \ell$ are holomorphic on $V$ and $\psi(0) = \Delta(p) \neq 0$, the restricted analytic function $\psi : V \to \mathbb{R}$ is not identically zero on the connected disk $V$.
39. By the analyticity of $\psi$ on the open disk $V \subset \mathbb{C}$ and the identity theorem (steps 16–18), the zero set $Z_\psi := \{\zeta \in V : \psi(\zeta) = 0\}$ is a discrete subset of $V$ having only finitely many points in the compact rectangle $K_\delta \subset V$.
40. Applying the exact piecewise-linear detour construction of steps 20–22 chooses $t_0 \in (0, \delta]$ avoiding the finitely many points of $Z_\psi \cap K_\delta$ and produces a continuous path $t \mapsto \ell(\gamma(t))$ in $B \setminus Z$ joining $p$ to $q$.
41. Therefore $B \setminus Z$ is path-connected for every open ball $B \subseteq \Omega$.
42. Finally, given arbitrary points $p, q \in \Omega \setminus Z$, choose a finite chain of open balls $B_1, \dots, B_N \subseteq \Omega$ covering a path from $p$ to $q$ in $\Omega$, pick intermediate points $r_k \in (B_k \cap B_{k+1}) \setminus Z$ using step 35 (density of $\Omega \setminus Z$), and join consecutive points inside each $B_k \setminus Z$ using step 41.
43. Concatenating these $N$ paths produces a continuous path in $\Omega \setminus Z$ from $p$ to $q$.
44. Hence $\Omega \setminus Z$ is path-connected and connected.
