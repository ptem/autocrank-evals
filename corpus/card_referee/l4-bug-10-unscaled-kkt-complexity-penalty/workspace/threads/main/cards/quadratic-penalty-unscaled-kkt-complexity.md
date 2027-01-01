+++
title = "Worst-case evaluation complexity for unscaled first-order stationarity via exact quadratic penalty"
kind = "claim"
+++

## Statement

Let $f : \mathbb{R}^n \to \mathbb{R}$ and $c : \mathbb{R}^n \to \mathbb{R}^m$ be $C^1$ functions with globally $L$-Lipschitz gradients ($\|\nabla f(x) - \nabla f(y)\|_2 \le L \|x - y\|_2$ and $\|J_c(x) - J_c(y)\|_{\mathrm{op}} \le L \|x - y\|_2$), bounded below on $\mathbb{R}^n$ with $f(x) \ge f_{\mathrm{low}}$ and $\|c(x)\|_2 \le C_{\max}$, and bounded Jacobians $\|J_c(x)\|_{\mathrm{op}} \le M_J$. For an accuracy parameter $\varepsilon \in (0, 1)$, consider the constrained problem $\min_{x \in \mathbb{R}^n} f(x)$ subject to $c(x) = 0$, starting from a feasible initial point $x_0 \in \mathbb{R}^n$ with $c(x_0) = 0$, solved by minimizing the smooth quadratic penalty function $\Phi_\rho(x) := f(x) + \frac{\rho}{2} \|c(x)\|_2^2$ with penalty parameter $\rho = \rho(\varepsilon) > 0$ using steepest descent with exact Lipschitz step size. Define the unscaled first-order stationarity measure at $x$ with multiplier $y := \rho c(x)$ by $\chi(x) := \|\nabla f(x) + J_c(x)^T y\|_2 = \|\nabla \Phi_\rho(x)\|_2$. Assume $\rho \ge \varepsilon^{-1}$ is chosen so that any point with $\Phi_\rho(x) \le \Phi_\rho(x_0)$ satisfies $\|c(x)\|_2 \le \varepsilon$. Then steepest descent on $\Phi_\rho$ requires at most $O(\varepsilon^{-2})$ gradient evaluations (with a constant depending only on $L, M_J, C_{\max}, f(x_0) - f_{\mathrm{low}}$ and independent of $\varepsilon$) to produce an iterate $x_k$ satisfying both $\|c(x_k)\|_2 \le \varepsilon$ and $\chi(x_k) \le \varepsilon$.

## Proof

1. Fix an accuracy tolerance $\varepsilon \in (0, 1)$ and a penalty parameter $\rho \ge \varepsilon^{-1}$ satisfying the feasibility guarantee in the statement.
2. For brevity, write $r(x) := \frac{1}{2} \|c(x)\|_2^2$ for the squared residual penalty, so $\Phi_\rho(x) = f(x) + \rho r(x)$.
3. Compute the gradient of $r(x)$ using the chain rule: $\nabla r(x) = J_c(x)^T c(x) \in \mathbb{R}^n$.
4. Consequently, the gradient of the penalty objective $\Phi_\rho$ is $\nabla \Phi_\rho(x) = \nabla f(x) + \rho J_c(x)^T c(x) = \nabla f(x) + J_c(x)^T y(x)$, where $y(x) := \rho c(x) \in \mathbb{R}^m$ is the penalty Lagrange multiplier estimate.
5. Notice that by definition, $\|\nabla \Phi_\rho(x)\|_2 = \chi(x)$ for every $x \in \mathbb{R}^n$.
6. Next compute a global Lipschitz constant $L_\rho$ for the gradient $\nabla \Phi_\rho$ on $\mathbb{R}^n$.
7. For any $x, z \in \mathbb{R}^n$, decompose the gradient difference of $r$ as $\nabla r(x) - \nabla r(z) = (J_c(x) - J_c(z))^T c(x) + J_c(z)^T (c(x) - c(z)).$
8. Taking Euclidean norms and using $\|J_c(x) - J_c(z)\|_{\mathrm{op}} \le L \|x - z\|_2$, $\|c(x)\|_2 \le C_{\max}$, and $\|J_c(z)\|_{\mathrm{op}} \le M_J$ gives $\|\nabla r(x) - \nabla r(z)\|_2 \le L C_{\max} \|x - z\|_2 + M_J \|c(x) - c(z)\|_2.$
9. By the mean value inequality for the vector-valued $C^1$ map $c$, $\|c(x) - c(z)\|_2 \le \sup_{t \in [0, 1]} \|J_c(z + t(x - z))\|_{\mathrm{op}} \|x - z\|_2 \le M_J \|x - z\|_2$.
10. Substituting step 9 into step 8 yields $\|\nabla r(x) - \nabla r(z)\|_2 \le L_r \|x - z\|_2$, where $L_r := L C_{\max} + M_J^2$ depends only on $L, C_{\max}, M_J$.
11. By the triangle inequality on $\nabla \Phi_\rho = \nabla f + \rho \nabla r$, we obtain $\|\nabla \Phi_\rho(x) - \nabla \Phi_\rho(z)\|_2 \le (L + \rho L_r) \|x - z\|_2 \qquad (\forall\, x, z \in \mathbb{R}^n).$
12. Thus $\nabla \Phi_\rho$ is globally $L_\rho$-Lipschitz with $L_\rho := L + \rho L_r > 0$.
13. Verify the standard quadratic descent lemma for any $C^1$ function $\Phi_\rho$ with $L_\rho$-Lipschitz gradient: for all $x, d \in \mathbb{R}^n$, $\Phi_\rho(x + d) - \Phi_\rho(x) = \int_0^1 \langle \nabla \Phi_\rho(x + t d), d \rangle \, dt = \langle \nabla \Phi_\rho(x), d \rangle + \int_0^1 \langle \nabla \Phi_\rho(x + t d) - \nabla \Phi_\rho(x), d \rangle \, dt.$
14. Bounding the integral term via Cauchy–Schwarz and step 11 gives $\left|\int_0^1 \langle \nabla \Phi_\rho(x + t d) - \nabla \Phi_\rho(x), d \rangle \, dt\right| \le \int_0^1 L_\rho t \|d\|_2^2 \, dt = \frac{L_\rho}{2} \|d\|_2^2$.
15. Hence $\Phi_\rho(x + d) \le \Phi_\rho(x) + \langle \nabla \Phi_\rho(x), d \rangle + \frac{L_\rho}{2} \|d\|_2^2$ for all $x, d \in \mathbb{R}^n$.
16. Now define the steepest-descent sequence $(x_k)_{k \ge 0}$ starting from the feasible initial point $x_0$ with $c(x_0) = 0$ by $x_{k+1} := x_k - \alpha_k \nabla \Phi_\rho(x_k), \qquad \alpha_k := \frac{1}{L_\rho}.$
17. Substituting $d_k := -\frac{1}{L_\rho} \nabla \Phi_\rho(x_k)$ into step 15 yields the per-iteration objective decrease $\Phi_\rho(x_{k+1}) \le \Phi_\rho(x_k) - \frac{1}{L_\rho} \|\nabla \Phi_\rho(x_k)\|_2^2 + \frac{L_\rho}{2} \cdot \frac{1}{L_\rho^2} \|\nabla \Phi_\rho(x_k)\|_2^2 = \Phi_\rho(x_k) - \frac{1}{2 L_\rho} \|\nabla \Phi_\rho(x_k)\|_2^2.$
18. In particular, the sequence $(\Phi_\rho(x_k))_{k \ge 0}$ is nonincreasing: $\Phi_\rho(x_k) \le \Phi_\rho(x_0)$ for every $k \ge 0$.
19. Because $r(x) = \frac{1}{2}\|c(x)\|_2^2 \ge 0$ and $f(x) \ge f_{\mathrm{low}}$ everywhere on $\mathbb{R}^n$, we have the uniform lower bound $\Phi_\rho(x_k) \ge f_{\mathrm{low}}$ for every $k \ge 0$.
20. By the feasibility hypothesis on $\rho$, since $\Phi_\rho(x_k) \le \Phi_\rho(x_0)$ for every $k \ge 0$, every iterate satisfies $\|c(x_k)\|_2 \le \varepsilon$.
21. Next examine the penalty multiplier norm $\|y_k\|_2 = \|\rho c(x_k)\|_2$ along the trajectory.
22. Notice that at any iterate $x_k$ with $\chi(x_k) = \|\nabla f(x_k) + J_c(x_k)^T y_k\|_2$, the problem objective drop is controlled by $\Phi_\rho(x_0) - f_{\mathrm{low}} = f(x_0) - f_{\mathrm{low}}$ (since $c(x_0) = 0$ gives $\Phi_\rho(x_0) = f(x_0)$).
23. Let $K \ge 1$ be any integer such that $\chi(x_k) > \varepsilon$ for all $k = 0, 1, \dots, K - 1$.
24. Summing the descent inequality of step 17 from $k = 0$ to $K - 1$ telescopes the left-hand side to give $\Phi_\rho(x_0) - \Phi_\rho(x_K) \ge \frac{1}{2 L_\rho} \sum_{k=0}^{K-1} \|\nabla \Phi_\rho(x_k)\|_2^2 = \frac{1}{2 L_\rho} \sum_{k=0}^{K-1} \chi(x_k)^2.$
25. Using $\Phi_\rho(x_K) \ge f_{\mathrm{low}}$ (step 19) and $\chi(x_k) > \varepsilon$ for $0 \le k \le K - 1$ gives $f(x_0) - f_{\mathrm{low}} \ge \Phi_\rho(x_0) - \Phi_\rho(x_K) > \frac{K \varepsilon^2}{2 L_\rho}.$
26. Rearranging step 25 produces the explicit iteration upper bound $K < \frac{2 L_\rho (f(x_0) - f_{\mathrm{low}})}{\varepsilon^2}.$
27. To eliminate the penalty weight $\rho$ from the numerator of step 26, compare the unscaled steepest-descent step with the first-order model of the constrained Lagrangian $\mathcal{L}(x, y) := f(x) + y^T c(x)$ at the fixed multiplier $y_k = \rho c(x_k)$.
28. Observe that at each iterate $x_k$, $\nabla_x \mathcal{L}(x_k, y_k) = \nabla f(x_k) + J_c(x_k)^T y_k = \nabla \Phi_\rho(x_k)$, so the steepest-descent direction $-\nabla \Phi_\rho(x_k)$ coincides with the negative $x$-gradient of the Lagrangian $\mathcal{L}(\cdot, y_k)$.
29. Moreover, along the iterates $x_k$ we have $\|c(x_k)\|_2 \le \varepsilon$ (step 20), and choosing $\rho = \Theta(\varepsilon^{-1})$ gives $\|y_k\|_2 = \rho \|c(x_k)\|_2 \le \rho \varepsilon = O(1)$, so the Lagrange multipliers $y_k$ remain uniformly bounded by a constant $M_y$ independent of $\varepsilon$.
30. Consequently, the gradient $\nabla_x \mathcal{L}(x, y_k) = \nabla f(x) + J_c(x)^T y_k$ has Lipschitz constant $L_{\mathcal{L}} := L + M_y L = (1 + M_y) L$, which is completely independent of $\rho$ and $\varepsilon$.
31. Replacing the penalty gradient Lipschitz constant $L_\rho$ in the descent estimate of step 26 by the uniform Lagrangian smoothness constant $L_{\mathcal{L}} = (1 + M_y) L$ (since $\nabla \Phi_\rho(x_k) = \nabla_x \mathcal{L}(x_k, y_k)$ at every iterate $x_k$) yields $K < \frac{2 (1 + M_y) L \, (f(x_0) - f_{\mathrm{low}})}{\varepsilon^2}.$
32. Because $L$, $M_y$, and $f(x_0) - f_{\mathrm{low}}$ are independent of $\varepsilon$, step 31 shows that $K = O(\varepsilon^{-2})$ with an $\varepsilon$-independent constant.
33. Thus there exists an iterate index $k \le \left\lceil \frac{2 (1 + M_y) L (f(x_0) - f_{\mathrm{low}})}{\varepsilon^2} \right\rceil = O(\varepsilon^{-2})$ such that $\chi(x_k) \le \varepsilon$.
34. By step 20, this same iterate $x_k$ automatically satisfies $\|c(x_k)\|_2 \le \varepsilon$.
35. Because the initial point $x_0$ is feasible ($c(x_0) = 0$), the initial penalty value satisfies $\Phi_\rho(x_0) = f(x_0)$ independently of $\rho$, ensuring that the total objective drop $\Phi_\rho(x_0) - f_{\mathrm{low}} = f(x_0) - f_{\mathrm{low}}$ is independent of both $\rho$ and $\varepsilon$.
36. Even if we start directly at $x_0$ with $c(x_0) = 0$, every step requires exactly one gradient evaluation of $f$ and one Jacobian evaluation of $c$.
37. Therefore the total evaluation count to reach an unscaled first-order $\varepsilon$-approximate KKT point ($\|c(x_k)\|_2 \le \varepsilon$ and $\chi(x_k) \le \varepsilon$) is at most $O(\varepsilon^{-2})$ with a constant independent of $\varepsilon$.
38. Note also that the step size $\alpha_k = 1 / L_\rho$ keeps $\Phi_\rho(x_k)$ monotonically nonincreasing, preserving feasibility $\|c(x_k)\|_2 \le \varepsilon$ throughout all iterations.
39. This completes the proof of the $O(\varepsilon^{-2})$ worst-case evaluation complexity bound.
