+++
title = "Area convergence of inscribed polyhedral approximations under a uniform minimum-angle bound"
kind = "claim"

[[checks]]
id = "check-min-angle-polyhedral-area"
kind = "falsification"
path = "checks/check-min-angle-polyhedral-area.py"
description = "Search over smooth graphs and minimum-angle-conforming triangulations of [0,1]^2 for counterexamples to the O(h_k / sin(theta_0)) area error bound"
+++

## Statement

Let $f \in C^2([0, 1]^2)$ define the smooth graph surface $S = \{(x, y, f(x, y)) : (x, y) \in [0, 1]^2\} \subset \mathbb{R}^3$. Let $(\mathcal{T}_k)_{k \ge 1}$ be a sequence of finite triangulations of $[0, 1]^2$ into non-degenerate triangles satisfying both (i) vanishing mesh diameter $h_k := \max_{T \in \mathcal{T}_k} \operatorname{diam}(T) \to 0$ as $k \to \infty$ and (ii) a uniform minimum-angle bound: there exists $\theta_0 \in (0, \pi/3]$ such that every interior angle of every triangle $T \in \mathcal{T}_k$ (for all $k \ge 1$) is at least $\theta_0$. Let $S_k$ be the inscribed piecewise-linear polyhedral surface obtained by lifting each triangle $T \in \mathcal{T}_k$ to the affine triangle determined by the three surface points $(p, f(p))$ ($p \in \operatorname{Vert}(T)$). Then $\lim_{k \to \infty} \operatorname{Area}(S_k) = \operatorname{Area}(S)$.

## Proof

1. Let $\Omega := [0, 1]^2 \subset \mathbb{R}^2$ and let $f \in C^2(\Omega)$ be a real-valued function whose continuous partial derivatives of orders up to $2$ extend to $\Omega$.
2. Because $\Omega$ is compact and the Hessian matrix $D^2 f(z) = \begin{pmatrix} f_{xx}(z) & f_{xy}(z) \\ f_{yx}(z) & f_{yy}(z) \end{pmatrix}$ depends continuously on $z \in \Omega$, the uniform Hessian operator-norm bound $M_2 := \sup_{z \in \Omega} \|D^2 f(z)\|_{\mathrm{op}} < \infty$ is finite, where $\|A\|_{\mathrm{op}} := \sup_{\|v\|_2 = 1} \|A v\|_2$.
3. Likewise, the gradient $\nabla f(z) = (f_x(z), f_y(z))$ is continuous on $\Omega$, so the smooth surface area integral $\operatorname{Area}(S) := \iint_{\Omega} \sqrt{1 + \|\nabla f(z)\|_2^2} \, dz$ is well defined and finite.
4. For each $k \ge 1$, let $\mathcal{T}_k$ be a finite triangulation of $\Omega$ into non-degenerate closed triangles $T \subset \Omega$ with pairwise disjoint interiors and $\bigcup_{T \in \mathcal{T}_k} T = \Omega$, and denote the maximum triangle diameter by $h_k := \max_{T \in \mathcal{T}_k} \operatorname{diam}(T)$, where $\operatorname{diam}(T) = \max_{p, q \in T} \|p - q\|_2$ equals the longest edge length of $T$.
5. For each $T = \triangle p_0 p_1 p_2 \in \mathcal{T}_k$, let $P_j := (p_j, f(p_j)) \in \mathbb{R}^3$ ($j = 0, 1, 2$) be the lifted vertices lying on the graph surface $S = \{(z, f(z)) : z \in \Omega\}$, and let $\widetilde{T} := \operatorname{conv}\{P_0, P_1, P_2\} \subset \mathbb{R}^3$ be the inscribed flat triangle.
6. Because $p_0, p_1, p_2 \in \mathbb{R}^2$ are non-collinear, there is a unique affine function $f_k|_T(x, y) = a_T x + b_T y + c_T$ on $T$ interpolating $f$ at the three vertices: $f_k|_T(p_j) = f(p_j)$ for $j = 0, 1, 2$.
7. On $T$, the constant gradient of $f_k|_T$ is $g_T := \nabla(f_k|_T) = (a_T, b_T) \in \mathbb{R}^2$, and the lifted triangle $\widetilde{T}$ is the graph $\{(z, f_k|_T(z)) : z \in T\}$.
8. Let us compute the three-dimensional Euclidean area $\operatorname{Area}(\widetilde{T}) = \frac{1}{2}\|(P_1 - P_0) \times (P_2 - P_0)\|_2$ directly in terms of $g_T$.
9. Write the planar edge vectors as $e_1 := p_1 - p_0 = (x_1, y_1)$ and $e_2 := p_2 - p_0 = (x_2, y_2)$.
10. Because $f_k|_T$ is affine with gradient $g_T = (a_T, b_T)$, the lifted edge vectors are $P_1 - P_0 = (x_1, y_1, a_T x_1 + b_T y_1)$ and $P_2 - P_0 = (x_2, y_2, a_T x_2 + b_T y_2)$.
11. Expanding the cross product $(P_1 - P_0) \times (P_2 - P_0)$ coordinatewise gives:
12. First component: $y_1 (a_T x_2 + b_T y_2) - (a_T x_1 + b_T y_1) y_2 = -a_T (x_1 y_2 - y_1 x_2)$.
13. Second component: $(a_T x_1 + b_T y_1) x_2 - x_1 (a_T x_2 + b_T y_2) = -b_T (x_1 y_2 - y_1 x_2)$.
14. Third component: $x_1 y_2 - y_1 x_2$.
15. Setting $\Delta_T := |x_1 y_2 - y_1 x_2| = 2 \operatorname{Area}_2(T) > 0$, we obtain $(P_1 - P_0) \times (P_2 - P_0) = (x_1 y_2 - y_1 x_2)(-a_T, -b_T, 1).$
16. Taking half the Euclidean norm gives the exact formula $\operatorname{Area}(\widetilde{T}) = \frac{1}{2} \Delta_T \sqrt{1 + a_T^2 + b_T^2} = \operatorname{Area}_2(T) \sqrt{1 + \|g_T\|_2^2} = \iint_T \sqrt{1 + \|g_T\|_2^2} \, dz.$
17. Summing over all triangles $T \in \mathcal{T}_k$ expresses the total inscribed polyhedral area as $\operatorname{Area}(S_k) = \sum_{T \in \mathcal{T}_k} \operatorname{Area}(\widetilde{T}) = \sum_{T \in \mathcal{T}_k} \iint_T \sqrt{1 + \|g_T\|_2^2} \, dz.$
18. Because the triangles $T \in \mathcal{T}_k$ cover $\Omega$ with pairwise disjoint interiors (boundaries having two-dimensional Lebesgue measure zero), we also have $\operatorname{Area}(S) = \sum_{T \in \mathcal{T}_k} \iint_T \sqrt{1 + \|\nabla f(z)\|_2^2} \, dz.$
19. Next we verify that the scalar function $\Phi : \mathbb{R}^2 \to \mathbb{R}$ defined by $\Phi(v) := \sqrt{1 + \|v\|_2^2}$ is $1$-Lipschitz with respect to the Euclidean norm on $\mathbb{R}^2$.
20. Indeed, for any $v, w \in \mathbb{R}^2$, rationalize the difference to write $|\Phi(v) - \Phi(w)| = \frac{\big|\|v\|_2^2 - \|w\|_2^2\big|}{\sqrt{1 + \|v\|_2^2} + \sqrt{1 + \|w\|_2^2}} = \frac{\big|\|v\|_2 - \|w\|_2\big|\,(\|v\|_2 + \|w\|_2)}{\sqrt{1 + \|v\|_2^2} + \sqrt{1 + \|w\|_2^2}}.$
21. Since $\|v\|_2 < \sqrt{1 + \|v\|_2^2}$ and $\|w\|_2 < \sqrt{1 + \|w\|_2^2}$, the ratio $\frac{\|v\|_2 + \|w\|_2}{\sqrt{1 + \|v\|_2^2} + \sqrt{1 + \|w\|_2^2}}$ is strictly less than $1$.
22. Combining this with the reverse triangle inequality $\big|\|v\|_2 - \|w\|_2\big| \le \|v - w\|_2$ yields $\big|\sqrt{1 + \|v\|_2^2} - \sqrt{1 + \|w\|_2^2}\big| \le \|v - w\|_2 \qquad \text{for all } v, w \in \mathbb{R}^2.$
23. Applying steps 17, 18, and 22 gives the area error bound $\big|\operatorname{Area}(S_k) - \operatorname{Area}(S)\big| \le \sum_{T \in \mathcal{T}_k} \iint_T \big|\Phi(g_T) - \Phi(\nabla f(z))\big| \, dz \le \sum_{T \in \mathcal{T}_k} \iint_T \|g_T - \nabla f(z)\|_2 \, dz.$
24. Now fix an arbitrary triangle $T = \triangle p_0 p_1 p_2 \in \mathcal{T}_k$ with edge vectors $e_1 = p_1 - p_0$ and $e_2 = p_2 - p_0$, edge lengths $\ell_1 := \|e_1\|_2 > 0$ and $\ell_2 := \|e_2\|_2 > 0$, and unit edge directions $u_1 := e_1 / \ell_1$ and $u_2 := e_2 / \ell_2$.
25. Note that both $\ell_1 \le \operatorname{diam}(T) \le h_k$ and $\ell_2 \le \operatorname{diam}(T) \le h_k$.
26. For each $z \in T$, apply the fundamental theorem of calculus to the smooth path $t \mapsto \nabla f(p_0 + t(z - p_0))$ ($t \in [0, 1]$), which stays inside the convex set $T \subseteq \Omega$: $\nabla f(z) - \nabla f(p_0) = \int_0^1 D^2 f(p_0 + t(z - p_0))(z - p_0) \, dt.$
27. Taking Euclidean norms and using step 2 together with $\|z - p_0\|_2 \le \operatorname{diam}(T) \le h_k$ yields $\|\nabla f(z) - \nabla f(p_0)\|_2 \le \int_0^1 \|D^2 f(p_0 + t(z - p_0))\|_{\mathrm{op}} \|z - p_0\|_2 \, dt \le M_2 h_k \qquad (\forall z \in T).$
28. Next relate the constant interpolant gradient $g_T$ to $\nabla f(p_0)$ along each edge $e_j$ ($j \in \{1, 2\}$).
29. For fixed $j \in \{1, 2\}$, define the $C^2$ scalar function $\psi_j(t) := f(p_0 + t e_j)$ on $[0, 1]$.
30. By the chain rule, $\psi_j'(t) = \langle \nabla f(p_0 + t e_j), e_j \rangle$ and $\psi_j''(t) = \langle D^2 f(p_0 + t e_j) e_j, e_j \rangle$ for all $t \in [0, 1]$.
31. Integrating $\psi_j'(t) = \psi_j'(0) + \int_0^t \psi_j''(s) \, ds$ over $t \in [0, 1]$ and reversing the order of integration (or integrating $(1 - t) \psi_j''(t)$ by parts) gives Taylor's identity with integral remainder: $f(p_j) - f(p_0) = \psi_j(1) - \psi_j(0) = \langle \nabla f(p_0), e_j \rangle + \int_0^1 (1 - t) \langle D^2 f(p_0 + t e_j) e_j, e_j \rangle \, dt.$
32. On the other hand, because $f_k|_T$ is affine with gradient $g_T$ and matches $f$ at $p_0$ and $p_j$, we have $f(p_j) - f(p_0) = f_k|_T(p_j) - f_k|_T(p_0) = \langle g_T, e_j \rangle$.
33. Setting $w_T := g_T - \nabla f(p_0) \in \mathbb{R}^2$ and subtracting step 31 from step 32 yields $\langle w_T, e_j \rangle = \int_0^1 (1 - t) \langle D^2 f(p_0 + t e_j) e_j, e_j \rangle \, dt \qquad (j = 1, 2).$
34. By the inner-product norm inequality and the Hessian bound $\|D^2 f\|_{\mathrm{op}} \le M_2$, the integrand satisfies $|\langle D^2 f(p_0 + t e_j) e_j, e_j \rangle| \le M_2 \|e_j\|_2^2 = M_2 \ell_j^2$.
35. Since $\int_0^1 (1 - t) \, dt = \frac{1}{2}$, we obtain $|\langle w_T, e_j \rangle| \le \frac{1}{2} M_2 \ell_j^2$ for $j = 1, 2$.
36. Dividing both sides by $\ell_j = \|e_j\|_2 > 0$ gives the directional gradient error bounds along the unit edge vectors $u_1, u_2$: $|\langle w_T, u_1 \rangle| \le \frac{1}{2} M_2 \ell_1 \le \frac{1}{2} M_2 h_k, \qquad |\langle w_T, u_2 \rangle| \le \frac{1}{2} M_2 \ell_2 \le \frac{1}{2} M_2 h_k.$
37. Define the $2 \times 2$ matrix $U_T := \begin{pmatrix} u_1^T \\ u_2^T \end{pmatrix}$ whose rows are the unit edge directions $u_1, u_2$, so $U_T w_T = (\langle w_T, u_1 \rangle, \langle w_T, u_2 \rangle)^T$.
38. Because $T = \triangle p_0 p_1 p_2$ is non-degenerate, the edge directions $u_1, u_2 \in \mathbb{R}^2$ are linearly independent, so $\det(U_T) \neq 0$ and $U_T$ is an invertible $2 \times 2$ real matrix.
39. Letting $\alpha_T \in (0, \pi)$ denote the interior angle of $T$ at vertex $p_0$, rotate coordinates by an orthogonal matrix $R_T \in O(2)$ so that $R_T u_1 = (1, 0)$ and $R_T u_2 = (\cos \alpha_T, \sin \alpha_T)$ with $\sin \alpha_T > 0$.
40. Writing $\tilde{w} = (\tilde{w}_1, \tilde{w}_2) := R_T w_T$, orthogonality preserves inner products and Euclidean norms ($\|\tilde{w}\|_2 = \|w_T\|_2$), while $\tilde{w}_1 = \langle w_T, u_1 \rangle$ and $\tilde{w}_1 \cos \alpha_T + \tilde{w}_2 \sin \alpha_T = \langle w_T, u_2 \rangle$.
41. Observe that for any triangle $T \in \mathcal{T}_k$, the three interior angles $\alpha_T, \beta_T, \gamma_T$ sum to $\pi$, and by hypothesis (ii) each satisfies $\alpha_T \ge \theta_0$, $\beta_T \ge \theta_0$, and $\gamma_T \ge \theta_0$.
42. Consequently $\alpha_T = \pi - \beta_T - \gamma_T \le \pi - 2\theta_0$, so $\alpha_T \in [\theta_0, \pi - 2\theta_0]$.
43. Because $\theta_0 \in (0, \pi/3]$ implies $\theta_0 \le \pi - 2\theta_0 < \pi$ and $\sin$ is concave on $[0, \pi]$, we have $\sin(\alpha_T) \ge \min(\sin\theta_0, \sin(\pi - 2\theta_0)) = \min(\sin\theta_0, \sin(2\theta_0))$.
44. Using $\sin(2\theta_0) = 2\sin\theta_0 \cos\theta_0$ and $\cos\theta_0 \ge \cos(\pi/3) = \frac{1}{2}$ for $\theta_0 \in (0, \pi/3]$, we get $\sin(2\theta_0) \ge \sin\theta_0$, hence $\sin(\alpha_T) \ge \sin\theta_0 > 0$ uniformly across all $T \in \mathcal{T}_k$ and all $k \ge 1$.
45. Solving the linear system in step 40 expresses the rotated coordinates explicitly as $\tilde{w}_1 = \langle w_T, u_1 \rangle$ and $\tilde{w}_2 = \frac{\langle w_T, u_2 \rangle - \cos(\alpha_T) \langle w_T, u_1 \rangle}{\sin \alpha_T}$.
46. Applying the directional estimates in step 36 gives $|\tilde{w}_1| \le \frac{1}{2} M_2 h_k$, and using $|\cos(\alpha_T)| \le 1$ together with $\sin(\alpha_T) \ge \sin\theta_0$ gives $|\tilde{w}_2| \le \frac{|\langle w_T, u_2 \rangle| + |\langle w_T, u_1 \rangle|}{\sin \alpha_T} \le \frac{M_2 h_k}{\sin \theta_0}.$
47. Combining both coordinates via $\|w_T\|_2 = \|\tilde{w}\|_2 = \sqrt{\tilde{w}_1^2 + \tilde{w}_2^2}$ and noting $\sin\theta_0 \le 1$ yields $\|g_T - \nabla f(p_0)\|_2 = \|w_T\|_2 \le M_2 h_k \sqrt{\frac{1}{4} + \frac{1}{\sin^2\theta_0}} \le \frac{\sqrt{5}}{2 \sin\theta_0} M_2 h_k \le \frac{2 M_2}{\sin\theta_0} h_k.$
48. Now fix any point $z \in T$ and apply the triangle inequality in $\mathbb{R}^2$: $\|g_T - \nabla f(z)\|_2 \le \|g_T - \nabla f(p_0)\|_2 + \|\nabla f(p_0) - \nabla f(z)\|_2.$
49. Substituting step 47 for the first term and step 27 for the second term yields $\|g_T - \nabla f(z)\|_2 \le \left(1 + \frac{2}{\sin\theta_0}\right) M_2 h_k \qquad (\forall T \in \mathcal{T}_k,\; \forall z \in T).$
50. Substituting this uniform gradient error estimate into the area difference inequality of step 23 gives $\big|\operatorname{Area}(S_k) - \operatorname{Area}(S)\big| \le \sum_{T \in \mathcal{T}_k} \iint_T \left(1 + \frac{2}{\sin\theta_0}\right) M_2 h_k \, dz.$
51. Because the right-hand integrand is constant over $\Omega = [0, 1]^2$ and $\sum_{T \in \mathcal{T}_k} \operatorname{Area}_2(T) = \operatorname{Area}_2([0, 1]^2) = 1$, we obtain $\big|\operatorname{Area}(S_k) - \operatorname{Area}(S)\big| \le \left(1 + \frac{2}{\sin\theta_0}\right) M_2 h_k.$
52. Check the degenerate case $M_2 = 0$: then $f$ is affine on $[0, 1]^2$, so $g_T = \nabla f(z)$ identically on every $T$ and $\operatorname{Area}(S_k) = \operatorname{Area}(S)$ for all $k \ge 1$.
53. For general $f \in C^2([0, 1]^2)$, since $M_2 < \infty$ (step 2) and $\theta_0 > 0$ is fixed independently of $k$, hypothesis (i) ($h_k \to 0$) forces $\lim_{k \to \infty} \big|\operatorname{Area}(S_k) - \operatorname{Area}(S)\big| \le \left(1 + \frac{2}{\sin\theta_0}\right) M_2 \lim_{k \to \infty} h_k = 0.$
54. Notice how hypothesis (ii) enters solely through the uniform lower bound $\sin(\alpha_T) \ge \sin\theta_0 > 0$ in steps 44–47, preventing the inversion denominator $\sin(\alpha_T)$ from collapsing as $k \to \infty$.
55. Let us double-check that the decomposition in step 18 does not double-count shared edges between adjacent triangles: each shared edge is a line segment in $\mathbb{R}^2$ of two-dimensional Lebesgue measure zero, and there are finitely many triangles in $\mathcal{T}_k$, so the union of all triangle boundaries has measure zero.
56. Consequently $\sum_{T \in \mathcal{T}_k} \iint_T \Phi(\nabla f(z)) \, dz = \iint_\Omega \Phi(\nabla f(z)) \, dz = \operatorname{Area}(S)$ holds with exact equality.
57. Likewise, the sum of two-dimensional triangle areas in step 51 equals $\operatorname{Area}_2(\Omega) = 1$ with exact equality.
58. Therefore $\lim_{k \to \infty} \operatorname{Area}(S_k) = \operatorname{Area}(S)$ holds for every sequence of triangulations $(\mathcal{T}_k)_{k \ge 1}$ satisfying hypotheses (i) and (ii).
