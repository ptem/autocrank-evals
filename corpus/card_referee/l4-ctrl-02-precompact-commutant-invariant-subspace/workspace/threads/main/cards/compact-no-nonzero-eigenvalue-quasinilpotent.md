+++
title = "Power-norm root decay for compact operators without nonzero eigenvalues"
kind = "lemma"
deps = ["precompact-operator-commutant-def", "infinite-dim-compact-not-identity"]
+++

## Statement

Let $X$ be a complex Banach space and let $K \in \mathcal{B}(X)$ be a compact operator having no nonzero eigenvalues ($\ker(K - \lambda I) = \{0\}$ for every $\lambda \in \mathbb{C} \setminus \{0\}$). Then $\lim_{n \to \infty} \|K^n\|^{1/n} = 0$.

## Proof

1. Fix an arbitrary nonzero scalar $\lambda \in \mathbb{C} \setminus \{0\}$ and set $T := \lambda I - K \in \mathcal{B}(X)$.
2. By hypothesis $\ker(T) = \{0\}$, so $T$ is injective. We first prove that $T$ is bounded below (hence has closed range): if not, pick unit vectors $(x_n)$ with $\|T x_n\| \to 0$.
3. Since $K$ is compact and $\|x_n\| = 1$, pass to a subsequence so that $K x_{n_j} \to w \in X$.
4. Then $\lambda x_{n_j} = T x_{n_j} + K x_{n_j} \to w$, so $x_{n_j} \to x := \lambda^{-1} w$ with $\|x\| = 1$, and by continuity $T x = \lim T x_{n_j} = 0$, contradicting $\ker(T) = \{0\}$.
5. Thus $T$ has closed range $R_1 := T(X)$, and by induction $R_m := T^m(X)$ is a closed subspace of $X$ for every $m \ge 1$ (indeed, $T^m = \lambda^m I - K_m$ where $K_m := \lambda^m I - (\lambda I - K)^m$ is compact and $\ker(T^m) = \{0\}$ by injectivity of $T$, so the same argument shows $T^m$ is bounded below!).
6. Next we show $T$ is surjective ($R_1 = X$): suppose for contradiction that $R_1 \subsetneq X$.
7. Because $T$ is injective, the strict inclusion $R_1 \subsetneq X$ implies $R_{m+1} = T^m(R_1) \subsetneq T^m(X) = R_m$ for every $m \ge 1$, giving a strictly descending chain of closed subspaces $X = R_0 \supsetneq R_1 \supsetneq R_2 \supsetneq \dots$.
8. Applying part (1) of `infinite-dim-compact-not-identity` inside each Banach space $R_m$ to the proper closed subspace $R_{m+1} \subsetneq R_m$ produces a sequence $(u_m)_{m \ge 0}$ with $u_m \in R_m$, $\|u_m\| = 1$, and $\operatorname{dist}(u_m, R_{m+1}) \ge 1/2$.
9. For any $0 \le m < n$, notice that $K u_m - K u_n = \lambda u_m - (T u_m + \lambda u_n - T u_n)$, where $T u_m \in R_{m+1}$, $\lambda u_n \in R_n \subseteq R_{m+1}$, and $T u_n \in R_{n+1} \subseteq R_{m+1}$.
10. Hence $\|K u_m - K u_n\| = |\lambda|\,\|u_m - \lambda^{-1}(T u_m + \lambda u_n - T u_n)\| \ge |\lambda| \operatorname{dist}(u_m, R_{m+1}) \ge |\lambda|/2 > 0$ for all $m < n$, contradicting compactness of $K$.
11. Therefore $T = \lambda I - K$ is a bounded bijection on $X$, hence invertible in $\mathcal{B}(X)$ by the open mapping theorem for every $\lambda \in \mathbb{C} \setminus \{0\}$.
12. Equivalently, the operator $I - z K$ is invertible in $\mathcal{B}(X)$ for every complex number $z \in \mathbb{C}$ (for $z = 0$ it is $I$; for $z \neq 0$ it equals $z(z^{-1} I - K)$).
13. Consider the $\mathcal{B}(X)$-valued map $F(z) := (I - z K)^{-1}$ on $\mathbb{C}$. For any $z_0 \in \mathbb{C}$ and $h \in \mathbb{C}$ with $|h| \|K\| \|F(z_0)\| < 1$, the resolvent identity $I - (z_0 + h) K = (I - z_0 K)(I - h F(z_0) K)$ gives the norm-convergent Neumann series $F(z_0 + h) = \sum_{m=0}^\infty h^m (F(z_0) K)^m F(z_0)$, so $F$ is holomorphic on all of $\mathbb{C}$.
14. Moreover, for $|z| < (\|K\| + 1)^{-1}$, the Neumann series gives $F(z) = \sum_{n=0}^\infty z^n K^n$ in norm.
15. Fix any continuous linear functional $\varphi \in \mathcal{B}(X)^*$ with $\|\varphi\| \le 1$; then $f_\varphi(z) := \varphi(F(z))$ is an entire scalar holomorphic function with Taylor series $\sum_{n=0}^\infty \varphi(K^n) z^n$ around $z = 0$.
16. Fix an arbitrary radius $R > 0$. Because $F : \mathbb{C} \to \mathcal{B}(X)$ is continuous on the compact circle $|z| = R$, $M(R) := \max_{|z| = R} \|F(z)\| < \infty$.
17. By Cauchy's integral formula on $|z| = R$ applied to $f_\varphi$, $|\varphi(K^n)| = \left|\frac{1}{2\pi i} \oint_{|z|=R} \frac{f_\varphi(z)}{z^{n+1}} \, dz\right| \le M(R) R^{-n}$ for every $\varphi \in \mathcal{B}(X)^*$ with $\|\varphi\| \le 1$.
18. Taking the supremum over all $\|\varphi\| \le 1$ (by Hahn–Banach) yields $\|K^n\| \le M(R) R^{-n}$ for all $n \ge 1$, so $\limsup_{n \to \infty} \|K^n\|^{1/n} \le 1/R$.
19. Because $R > 0$ was arbitrary, $\lim_{n \to \infty} \|K^n\|^{1/n} = 0$.
