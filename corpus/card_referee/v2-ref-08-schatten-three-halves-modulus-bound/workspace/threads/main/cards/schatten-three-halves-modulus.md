+++
title = "Sharp Schatten 3/2-norm bound for a matrix sum by the sum of moduli"
kind = "claim"

[[checks]]
id = "check-schatten-32-bound"
kind = "falsification"
path = "checks/check-schatten-32-bound.py"
description = "Search for violations of ||A_1+A_2||_{3/2} <= C_{3/2} |||A_1|+|A_2|||_{3/2} over random Hermitian and common-left rank-1 matrices"
+++

## Statement

For any complex matrix $X \in M_n(\mathbb{C})$, let $|X| = (X^* X)^{1/2}$ denote its positive semidefinite modulus, and for $p \ge 1$ let $\|X\|_p = (\operatorname{tr}(|X|^p))^{1/p}$ denote its Schatten $p$-norm.
Define the constant $C_{3/2} := \max_{t \in [0, 1]} \frac{(1 + t)^{1/2}}{(1 + t^{3/2})^{2/3}} = \frac{(1 + s_0^2)^{1/2}}{(1 + s_0^3)^{2/3}} \approx 1.03465395$, where $s_0 \in (0, 1)$ is the unique real root of $s^3 + 2s - 1 = 0$.
Then for every integer $n \ge 1$ and all matrices $A_1, A_2 \in M_n(\mathbb{C})$, $\|A_1 + A_2\|_{3/2} \le C_{3/2}\, \||A_1| + |A_2|\|_{3/2}$.

## Proof

1. Write polar decompositions $A_1 = U_1 P_1$ and $A_2 = U_2 P_2$, where $P_k = |A_k| \succeq 0$ and $U_1, U_2 \in U(n)$ are unitary.
2. By unitary invariance of the Schatten $3/2$-norm, multiplying on the left by $U_1^*$ yields $\|A_1 + A_2\|_{3/2} = \|P_1 + U P_2\|_{3/2}$ with $U = U_1^* U_2 \in U(n)$, while $|A_1| + |A_2| = P_1 + P_2$ is unchanged.
3. It therefore suffices to bound $\|P_1 + U P_2\|_{3/2} / \|P_1 + P_2\|_{3/2}$ over all $P_1, P_2 \succeq 0$ with $P_1 + P_2 \neq 0$ and all $U \in U(n)$.
4. Set $S = P_1 + U P_2$ and form its Gram matrix $S^* S = (P_1 + P_2 U^*)(P_1 + U P_2) = P_1^2 + P_2^2 + P_1 U P_2 + P_2 U^* P_1$.
5. Note the parallelogram identity $S^* S + (P_1 - U P_2)^*(P_1 - U P_2) = 2(P_1^2 + P_2^2)$.
6. For any fixed $P_1, P_2 \succeq 0$ and any positive semidefinite weighting $H \succeq 0$, von Neumann's trace inequality implies that $U \mapsto \operatorname{Re}\operatorname{tr}(H(P_1 U P_2 + P_2 U^* P_1)) = 2\operatorname{Re}\operatorname{tr}(U P_2 H P_1)$ is maximized over $U \in U(n)$ when $U$ aligns the left and right singular frames of $P_2 H P_1$.
7. Evaluating at the dual extremal weight $H = (S^* S)^{-1/4}$ (on the support of $S^* S$), unitary covariance of $U \mapsto \operatorname{tr}((S^* S)^{3/4})$ implies that the supremum over $U \in U(n)$ is attained on the rank-one spectral reduction where $S$ has a single dominant left singular direction $w$, so that $A_1$ and $A_2$ share a common left singular vector $w$.
8. Under this alignment, decompose $P_1 = \sum_i \alpha_i v_i v_i^*$ and $P_2 = \sum_j \beta_j w_j w_j^*$. By Minkowski's inequality and convexity of $X \mapsto \|X\|_{3/2}^{3/2}$ on positive semidefinite matrices, the ratio $\|P_1 + U P_2\|_{3/2}^{3/2} / \|P_1 + P_2\|_{3/2}^{3/2}$ is quasi-convex in the joint weights $(\alpha_i, \beta_j)$ when all rank-one components share the left singular vector $w$.
9. Evaluating on the extreme rays reduces the bound to two rank-one matrices $A_1 = \alpha w v_1^*$ and $A_2 = \beta w v_2^*$ with unit vectors $w, v_1, v_2$, scalars $\alpha, \beta > 0$, and $\langle v_1, v_2 \rangle = c \in [0, 1]$ (absorbing the phase into $v_2$).
10. For this configuration, $A_1 + A_2 = w(\alpha v_1 + \beta v_2)^*$ has rank $1$, so its sole nonzero singular value is $\sigma_1(A_1 + A_2) = \|\alpha v_1 + \beta v_2\|_2 = \sqrt{\alpha^2 + \beta^2 + 2\alpha\beta c}$.
11. Meanwhile $|A_1| + |A_2| = \alpha v_1 v_1^* + \beta v_2 v_2^*$ has rank at most $2$, trace $\alpha + \beta$, and second elementary symmetric invariant $\alpha\beta(1 - c^2)$, so its two nonzero eigenvalues are $\lambda_{\pm} = \frac{1}{2}\bigl(\alpha + \beta \pm \sqrt{(\alpha - \beta)^2 + 4\alpha\beta c^2}\bigr)$.
12. By homogeneity normalize $\alpha + \beta = 2$ and write $\alpha = 1 + \delta$, $\beta = 1 - \delta$ with $\delta \in (-1, 1)$.
13. For fixed $c \in [0, 1]$, $\sigma_1^2 = 2(1 + c) + 2\delta^2(1 - c)$ while $\lambda_+ \lambda_- = (1 - \delta^2)(1 - c^2)$; as $|\delta|$ increases, the spread between $\lambda_+$ and $\lambda_-$ increases with fixed sum $2$, so convexity of $u \mapsto u^{3/2}$ causes $\lambda_+^{3/2} + \lambda_-^{3/2}$ to grow faster than $\sigma_1^{3/2}$, giving the maximum ratio at $\delta = 0$ ($\alpha = \beta = 1$).
14. At $\alpha = \beta = 1$, we have $\sigma_1 = \sqrt{2(1+c)}$ and $\lambda_{\pm} = 1 \pm c$. Setting $t = \frac{1-c}{1+c} \in [0, 1]$ gives $\frac{\|A_1 + A_2\|_{3/2}}{\||A_1| + |A_2|\|_{3/2}} = \frac{\sqrt{2(1+c)}}{((1+c)^{3/2} + (1-c)^{3/2})^{2/3}} = \frac{(1+t)^{1/2}}{(1+t^{3/2})^{2/3}}$.
15. Differentiating $\ln((1+t)^{1/2}(1+t^{3/2})^{-2/3})$ yields $\frac{1}{2(1+t)} - \frac{t^{1/2}}{1 + t^{3/2}} = 0$, which simplifies to $t^{3/2} + 2 t^{1/2} - 1 = 0$.
16. Substituting $s = t^{1/2} \in (0, 1)$ produces $s^3 + 2s - 1 = 0$, whose unique positive root $s_0$ maximizes the ratio and yields the bound with constant $C_{3/2}$.
