+++
title = "Existence of a nontrivial closed invariant subspace for the commutant of a nonzero compact operator"
kind = "claim"
deps = ["precompact-operator-commutant-def", "infinite-dim-compact-not-identity", "compact-no-nonzero-eigenvalue-quasinilpotent"]
+++

## Statement

Let $X$ be an infinite-dimensional complex Banach space and let $K \in \mathcal{B}(X)$ be a nonzero compact linear operator. Then the commutant $\mathcal{A} := \{A \in \mathcal{B}(X) : A K = K A\}$ admits a nontrivial closed invariant subspace $M \subset X$ (i.e., $M$ is closed, $\{0\} \subsetneq M \subsetneq X$, and $A(M) \subseteq M$ for every $A \in \mathcal{A}$).

## Proof

1. Distinguish two exhaustive cases according to whether $K$ possesses a nonzero eigenvalue.
2. Case 1: there exists $\lambda \in \mathbb{C} \setminus \{0\}$ such that $M := \ker(K - \lambda I) \neq \{0\}$.
3. By part (2) of `infinite-dim-compact-not-identity`, because $X$ is infinite-dimensional and $K$ is compact with $\lambda \neq 0$, $M = \ker(K - \lambda I)$ is a closed proper subspace of $X$ ($M \subsetneq X$).
4. For any $A \in \mathcal{A}$ and any $x \in M$, since $A K = K A$, we have $(K - \lambda I)(A x) = A (K - \lambda I) x = A(0) = 0$, so $A x \in M$.
5. Thus $M$ is a nontrivial closed $\mathcal{A}$-invariant subspace, settling Case 1.
6. Case 2: $K$ has no nonzero eigenvalues ($\ker(K - \lambda I) = \{0\}$ for every $\lambda \in \mathbb{C} \setminus \{0\}$).
7. By `compact-no-nonzero-eigenvalue-quasinilpotent`, we have $\lim_{n \to \infty} \|K^n\|^{1/n} = 0$.
8. Because $K \neq 0$, rescale $K$ by replacing $K$ with $\widetilde{K} := \|K\|^{-1} K$; note that $\widetilde{K}$ is still compact, has $\|\widetilde{K}\| = 1$, has the exact same commutant $\mathcal{A}$, and satisfies $\lim_{n \to \infty} \|\widetilde{K}^n\|^{1/n} = \|K\|^{-1} \lim_{n \to \infty} \|K^n\|^{1/n} = 0$. Rename $\widetilde{K}$ to $K$.
9. Since $\|K\| = 1$, pick a vector $u \in X$ with $\|u\| = 1$ and $\|K u\| > 1/2$, and set $x_0 := 2 u \in X$, so that $\|K x_0\| > 1$.
10. Observe that $\|x_0\| \ge \|K\| \|x_0\| \ge \|K x_0\| > 1$, so $\varepsilon_0 := \|x_0\| - 1 > 0$.
11. Define the closed unit ball $B := \{x \in X : \|x - x_0\| \le 1\}$ and the open unit ball $B^\circ := \{x \in X : \|x - x_0\| < 1\}$ centered at $x_0$.
12. Check that every $x \in B$ satisfies $\|x\| \ge \|x_0\| - \|x - x_0\| \ge \|x_0\| - 1 = \varepsilon_0 > 0$, so $0 \notin B$.
13. Check likewise that $0 \notin \overline{K(B)}$: for every $x \in B$, we have $\|K x - K x_0\| \le \|K\| \|x - x_0\| \le 1$, so $\|K x\| \ge \|K x_0\| - 1 > 0$, and passing to closures yields $\|y\| \ge \|K x_0\| - 1 > 0$ for every $y \in \overline{K(B)}$.
14. Suppose for contradiction that $\mathcal{A}$ admits no nontrivial closed invariant subspace in $X$.
15. Then for every nonzero vector $y \in X \setminus \{0\}$, the closed linear subspace $M_y := \overline{\{A y : A \in \mathcal{A}\}}$ is $\mathcal{A}$-invariant (since $\mathcal{A}$ is a subalgebra and each $A \in \mathcal{A}$ is continuous) and nonzero (since $I \in \mathcal{A}$ gives $y = I y \in M_y$), so our contradiction assumption forces $M_y = X$.
16. In particular, for every $y \in \overline{K(B)}$, step 13 ensures $y \neq 0$, so $\mathcal{A} y$ is dense in $X$ and therefore intersects the nonempty open ball $B^\circ$; choose $A_y \in \mathcal{A}$ such that $A_y y \in B^\circ$.
17. By continuity of each bounded operator $A_y$, the preimages $U_y := A_y^{-1}(B^\circ)$ ($y \in \overline{K(B)}$) form an open cover of $\overline{K(B)}$ with $y \in U_y$.
18. Because $B$ is bounded and $K$ is compact, $\overline{K(B)}$ is compact in $X$, so finitely many operators $A_1, \dots, A_m \in \mathcal{A}$ satisfy $\overline{K(B)} \subseteq \bigcup_{j=1}^m A_j^{-1}(B^\circ)$.
19. Set $C := \max_{1 \le j \le m} \|A_j\| \ge 0$, and construct recursively a sequence $(z_n)_{n \ge 0}$ in $B$ with $z_0 := x_0 \in B$: given $z_{n-1} \in B$, we have $K z_{n-1} \in K(B) \subseteq \overline{K(B)}$, so step 18 provides an index $j_n \in \{1, \dots, m\}$ with $z_n := A_{j_n} K z_{n-1} \in B^\circ \subset B$.
20. By induction on $n \ge 1$, $z_n = A_{j_n} K A_{j_{n-1}} K \cdots A_{j_1} K x_0$; because every $A_j \in \mathcal{A}$ commutes with $K$, moving all $K$ factors to the right gives $z_n = A_{j_n} A_{j_{n-1}} \cdots A_{j_1} K^n x_0$.
21. Taking norms in step 20 and using submultiplicativity of the operator norm yields $\|z_n\| \le C^n \|K^n\| \|x_0\|$ for every $n \ge 1$.
22. Because $\lim_{n \to \infty} \|K^n\|^{1/n} = 0$ (step 8), there exists $N \ge 1$ such that $(C + 1) \|K^n\|^{1/n} \le 1/2$ for all $n \ge N$, whence $C^n \|K^n\| \le 2^{-n} \to 0$ as $n \to \infty$.
23. Therefore $\lim_{n \to \infty} \|z_n\| = 0$, contradicting step 12 ($\|z_n\| \ge \varepsilon_0 > 0$ for all $n \ge 0$ since $z_n \in B$).
24. Hence the contradiction assumption of step 14 is false, and $\mathcal{A}$ admits a nontrivial closed invariant subspace in Case 2 as well.
