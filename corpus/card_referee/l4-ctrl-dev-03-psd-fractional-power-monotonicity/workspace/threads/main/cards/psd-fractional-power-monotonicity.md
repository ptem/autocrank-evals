+++
title = "Order monotonicity of fractional powers of positive semidefinite Hermitian matrices"
kind = "claim"

[[checks]]
id = "check-psd-power-monotonicity"
kind = "falsification"
path = "checks/check-psd-power-monotonicity.py"
description = "Search over 300 non-commuting Hermitian positive semidefinite pairs (including rank-deficient pairs) for counterexamples to A^r <= B^r for r in (0, 1], and confirm the search detects violations at r = 2"
+++

## Statement

Let $n \ge 1$, and write $X \preceq Y$ for $n \times n$ complex Hermitian matrices $X, Y \in M_n(\mathbb{C})$ whenever $Y - X$ is positive semidefinite (i.e., $\langle v, (Y - X) v \rangle \ge 0$ for all $v \in \mathbb{C}^n$), and $X \succ 0$ when $X$ is strictly positive definite.
For any positive semidefinite Hermitian matrix $X = U \operatorname{diag}(\lambda_1, \dots, \lambda_n) U^*$ ($\lambda_j \ge 0$, $U$ unitary) and any real $r > 0$, define $X^r := U \operatorname{diag}(\lambda_1^r, \dots, \lambda_n^r) U^*$ (and $X^0 := I$ whenever $X \succ 0$).
Then for all $n \times n$ complex Hermitian matrices $A, B$ satisfying $0 \preceq A \preceq B$ and every real exponent $r \in (0, 1]$, we have $A^r \preceq B^r$.

## Proof

1. Throughout, equip $\mathbb{C}^n$ with the standard Euclidean inner product $\langle u, v \rangle := \sum_{j=1}^n \overline{u_j} v_j$ and norm $\|v\| := \langle v, v \rangle^{1/2}$, and equip $M_n(\mathbb{C})$ with the operator norm $\|M\| := \sup_{\|v\| = 1} \|Mv\|$ and spectral radius $\rho(M) := \max\{|\lambda| : \lambda \in \sigma(M)\}$.
2. We first record four elementary matrix facts used repeatedly below.
3. Fact A (congruence preserves order): if $X \preceq Y$ are Hermitian and $C \in M_n(\mathbb{C})$ is arbitrary, then $C^* X C \preceq C^* Y C$, because $\langle v, C^*(Y - X) C v \rangle = \langle Cv, (Y - X)(Cv) \rangle \ge 0$ for all $v \in \mathbb{C}^n$.
4. Fact B (contraction criterion): for any $M \in M_n(\mathbb{C})$, $\|M\| \le 1$ if and only if $M^* M \preceq I$, because $\|Mv\|^2 = \langle v, M^* M v \rangle \le \|v\|^2 = \langle v, I v \rangle$ for all $v \in \mathbb{C}^n$.
5. Fact C (adjoint norm equality): for any $M \in M_n(\mathbb{C})$, $\|M^*\| = \|M\|$. Indeed, this is trivial for $M = 0$; for $M \neq 0$, $\|M\|^2 = \sup_{\|v\|=1} \langle M^* M v, v \rangle \le \sup_{\|v\|=1} \|M^* M v\| = \|M^* M\| \le \|M^*\|\,\|M\|$, and dividing by $\|M\| > 0$ gives $\|M\| \le \|M^*\|$, while applying the same inequality to $M^*$ gives $\|M^*\| \le \|M^{**}\| = \|M\|$.
6. Fact D (spectral radius bounds): for any $M \in M_n(\mathbb{C})$, $\rho(M) \le \|M\|$ (if $Mv = \lambda v$ with $\|v\| = 1$, then $|\lambda| = \|Mv\| \le \|M\|$), $\rho(S M S^{-1}) = \rho(M)$ for every invertible $S \in \mathrm{GL}_n(\mathbb{C})$ (similar matrices share the same characteristic polynomial), and if $H = H^*$ is Hermitian then $\rho(H) = \|H\|$ (by unitary diagonalization $H = U \Lambda U^*$, where $\|H\| = \max_j |\lambda_j| = \rho(H)$).
7. Notice also that for any strictly positive definite Hermitian matrix $P \succ 0$ with unitary diagonalization $P = U \operatorname{diag}(\mu_1, \dots, \mu_n) U^*$ ($\mu_j > 0$), defining $P^s := U \operatorname{diag}(\mu_1^s, \dots, \mu_n^s) U^*$ for all real $s \in \mathbb{R}$ gives $P^s P^t = P^{s + t} = P^t P^s$, $(P^s)^* = P^s \succ 0$, and $(P^s)^{-1} = P^{-s}$ for all $s, t \in \mathbb{R}$.
8. We first prove the theorem on the open cone of strictly positive definite matrices: define the subset $E \subseteq [0, 1]$ by $E := \{r \in [0, 1] : \text{for all } n \times n \text{ Hermitian } A, B \text{ with } 0 \prec A \preceq B, \text{ we have } A^r \preceq B^r\}$.
9. Clearly $0 \in E$ because $A^0 = I = B^0$, and $1 \in E$ because $A^1 = A \preceq B = B^1$ by hypothesis.
10. Next we prove the base midpoint case $1/2 \in E$, i.e., $0 \prec A \preceq B \implies A^{1/2} \preceq B^{1/2}$.
11. Fix $0 \prec A \preceq B$, and set $P := A^{1/2} \succ 0$, $Q := B^{1/2} \succ 0$, and $D := Q - P$.
12. Because $P$ and $Q$ are Hermitian, $D = Q - P$ is Hermitian, so all eigenvalues of $D$ are real.
13. Assume for contradiction that $D$ is not positive semidefinite; then $D$ has a strictly negative eigenvalue $\lambda < 0$ with a corresponding unit eigenvector $v \in \mathbb{C}^n$ ($\|v\| = 1$, $Dv = \lambda v$).
14. Compute the symmetrized identity $(Q + P) D + D (Q + P) = (Q + P)(Q - P) + (Q - P)(Q + P) = (Q^2 - QP + PQ - P^2) + (Q^2 + QP - PQ - P^2) = 2(Q^2 - P^2) = 2(B - A)$, noting that the cross terms $QP$ and $PQ$ cancel identically even though $P$ and $Q$ need not commute.
15. Take the inner product of both sides of step 14 with $v$: $2 \langle v, (B - A) v \rangle = \langle v, (Q + P) D v \rangle + \langle v, D (Q + P) v \rangle$.
16. Because $D$ is Hermitian and $Dv = \lambda v$ with $\lambda \in \mathbb{R}$, we have $\langle v, (Q + P) D v \rangle = \lambda \langle v, (Q + P) v \rangle$ and $\langle v, D(Q + P) v \rangle = \langle Dv, (Q + P) v \rangle = \lambda \langle v, (Q + P) v \rangle$.
17. Summing the two terms in step 16 gives $2 \langle v, (B - A) v \rangle = 2 \lambda \langle v, (Q + P) v \rangle$.
18. Since $P \succ 0$, $Q \succ 0$, and $v \neq 0$, we have $\langle v, (Q + P) v \rangle = \langle v, Q v \rangle + \langle v, P v \rangle > 0$.
19. Multiplying by $\lambda < 0$ yields $2 \langle v, (B - A) v \rangle = 2 \lambda \langle v, (Q + P) v \rangle < 0$, contradicting the hypothesis $A \preceq B$ ($\langle v, (B - A) v \rangle \ge 0$).
20. Therefore $D = B^{1/2} - A^{1/2}$ has no negative eigenvalues, so $A^{1/2} \preceq B^{1/2}$; this proves $1/2 \in E$.
21. We next prove the stronger midpoint-closure property of $E$: for any $r, s \in E$, the midpoint $(r + s)/2$ also belongs to $E$.
22. Fix $r, s \in E$, and let $A, B \in M_n(\mathbb{C})$ satisfy $0 \prec A \preceq B$. We must show $A^{(r+s)/2} \preceq B^{(r+s)/2}$.
23. Since $r \in E$, we have $A^r \preceq B^r$. Since $B^{-r/2}$ is Hermitian and invertible (step 7), Fact A (congruence by $C = B^{-r/2}$) yields $B^{-r/2} A^r B^{-r/2} \preceq B^{-r/2} B^r B^{-r/2} = I$.
24. Writing $B^{-r/2} A^r B^{-r/2} = (A^{r/2} B^{-r/2})^* (A^{r/2} B^{-r/2})$ (using $(A^{r/2})^* = A^{r/2}$ and $(B^{-r/2})^* = B^{-r/2}$), Fact B gives $\|A^{r/2} B^{-r/2}\| \le 1$.
25. By Fact C (adjoint norm equality), we also obtain $\|B^{-r/2} A^{r/2}\| = \|(A^{r/2} B^{-r/2})^*\| = \|A^{r/2} B^{-r/2}\| \le 1$.
26. By the identical argument applied to $s \in E$ (giving $A^s \preceq B^s$ and $B^{-s/2} A^s B^{-s/2} \preceq I$), Fact B yields $\|A^{s/2} B^{-s/2}\| \le 1$.
27. Now define the Hermitian positive definite matrix $H := B^{-(r+s)/4} A^{(r+s)/2} B^{-(r+s)/4}$.
28. Observe that $H \preceq I$ holds if and only if $A^{(r+s)/2} \preceq B^{(r+s)/2}$: indeed, $H \preceq I$ implies by Fact A (congruence by $C = B^{(r+s)/4}$) that $A^{(r+s)/2} = B^{(r+s)/4} H B^{(r+s)/4} \preceq B^{(r+s)/4} I B^{(r+s)/4} = B^{(r+s)/2}$, and conversely.
29. Because $H \succ 0$ is Hermitian positive definite, all eigenvalues of $H$ are strictly positive, so $H \preceq I$ is equivalent to $\rho(H) \le 1$.
30. Define the invertible matrix $S := B^{-(r - s)/4}$ (invertible by step 7, with $S^{-1} = B^{(r - s)/4}$), and form the similarity transform $X := S H S^{-1}$.
31. Compute $X$ using ONLY commutativity among powers of $B$ with powers of $B$, and powers of $A$ with powers of $A$ (step 7): $X = B^{-(r - s)/4} \cdot B^{-(r + s)/4} A^{(r + s)/2} B^{-(r + s)/4} \cdot B^{(r - s)/4}$.
32. On the left, $B^{-(r - s)/4} B^{-(r + s)/4} = B^{(-(r - s) - (r + s))/4} = B^{-2r/4} = B^{-r/2}$.
33. On the right, $B^{-(r + s)/4} B^{(r - s)/4} = B^{(-(r + s) + (r - s))/4} = B^{-2s/4} = B^{-s/2}$.
34. In the middle, $A^{(r + s)/2} = A^{r/2} A^{s/2}$.
35. Substituting steps 32-34 into step 31 yields the exact factorization $X = (B^{-r/2} A^{r/2})(A^{s/2} B^{-s/2})$ (note that $X$ need NOT be Hermitian when $r \neq s$ and $A, B$ do not commute).
36. Even though $X$ is generally non-Hermitian, Fact D applies to every square matrix $X$ and gives $\rho(H) = \rho(S H S^{-1}) = \rho(X) \le \|X\|$.
37. By submultiplicativity of the operator norm $\|M_1 M_2\| \le \|M_1\|\,\|M_2\|$, together with steps 25 and 26, we obtain $\|X\| = \|(B^{-r/2} A^{r/2})(A^{s/2} B^{-s/2})\| \le \|B^{-r/2} A^{r/2}\|\,\|A^{s/2} B^{-s/2}\| \le 1 \cdot 1 = 1$.
38. Chaining steps 36 and 37 yields $\rho(H) \le 1$.
39. By steps 28 and 29, $\rho(H) \le 1$ implies $H \preceq I$ and hence $A^{(r+s)/2} \preceq B^{(r+s)/2}$.
40. Since $0 \prec A \preceq B$ were arbitrary, this proves $(r + s)/2 \in E$ for all $r, s \in E$.
41. Next we prove that $E$ contains all dyadic rationals $\mathcal{D} := \{k / 2^m : m \in \mathbb{Z}_{\ge 0},\, 0 \le k \le 2^m\} \subseteq [0, 1]$, by induction on $m \ge 0$.
42. For $m = 0$, the values $k / 2^0 \in \{0, 1\}$ both lie in $E$ by step 9.
43. Suppose $k / 2^m \in E$ for all $0 \le k \le 2^m$. Consider any $j / 2^{m+1}$ with $0 \le j \le 2^{m+1}$.
44. If $j = 2q$ is even, then $j / 2^{m+1} = q / 2^m \in E$ by the induction hypothesis.
45. If $j = 2q + 1$ is odd, then $0 \le q < q + 1 \le 2^m$, so both $r := q / 2^m$ and $s := (q + 1) / 2^m$ lie in $E$ by the induction hypothesis, and step 40 gives $(r + s)/2 = (2q + 1) / 2^{m+1} = j / 2^{m+1} \in E$.
46. By induction, $\mathcal{D} \subseteq E$.
47. Next we prove that $E$ is a closed subset of $[0, 1]$.
48. Let $(r_k)_{k \ge 1}$ be a sequence in $E$ converging to $r \in [0, 1]$, and fix arbitrary Hermitian matrices $0 \prec A \preceq B$.
49. Write unitary diagonalizations $A = U \operatorname{diag}(\alpha_1, \dots, \alpha_n) U^*$ and $B = V \operatorname{diag}(\beta_1, \dots, \beta_n) V^*$ with strictly positive eigenvalues $\alpha_j > 0$ and $\beta_j > 0$.
50. For each $j \in \{1, \dots, n\}$, the real exponential map $t \mapsto \alpha_j^t = e^{t \log \alpha_j}$ is continuous on $[0, 1]$, so $\alpha_j^{r_k} \to \alpha_j^r$ and $\beta_j^{r_k} \to \beta_j^r$ as $k \to \infty$.
51. Therefore $A^{r_k} = U \operatorname{diag}(\alpha_1^{r_k}, \dots, \alpha_n^{r_k}) U^* \to U \operatorname{diag}(\alpha_1^r, \dots, \alpha_n^r) U^* = A^r$ entrywise (and in operator norm), and similarly $B^{r_k} \to B^r$.
52. For every vector $v \in \mathbb{C}^n$ and every $k \ge 1$, since $r_k \in E$ we have $\langle v, (B^{r_k} - A^{r_k}) v \rangle \ge 0$.
53. Passing to the limit $k \to \infty$ gives $\langle v, (B^r - A^r) v \rangle = \lim_{k \to \infty} \langle v, (B^{r_k} - A^{r_k}) v \rangle \ge 0$ for all $v \in \mathbb{C}^n$, so $A^r \preceq B^r$.
54. Because $0 \prec A \preceq B$ were arbitrary, $r \in E$, proving that $E$ is closed in $[0, 1]$.
55. Because the dyadic rationals $\mathcal{D}$ are dense in $[0, 1]$ (for any $r \in [0, 1]$ and $m \ge 1$, setting $k_m := \lfloor 2^m r \rfloor$ satisfies $0 \le k_m \le 2^m$ and $|r - k_m / 2^m| \le 2^{-m} \to 0$) and $\mathcal{D} \subseteq E$ with $E$ closed in $[0, 1]$, we conclude $E = [0, 1]$.
56. Thus $0 \prec A \preceq B \implies A^r \preceq B^r$ holds for every $r \in [0, 1]$ on strictly positive definite matrices.
57. Finally, we extend the inequality from strictly positive definite matrices to arbitrary positive semidefinite matrices $0 \preceq A \preceq B$ for every $r \in (0, 1]$.
58. Fix $0 \preceq A \preceq B$ and $r \in (0, 1]$. For every real $\varepsilon > 0$, define $A_\varepsilon := A + \varepsilon I$ and $B_\varepsilon := B + \varepsilon I$.
59. For any unit vector $v \in \mathbb{C}^n$, $\langle v, A_\varepsilon v \rangle = \langle v, A v \rangle + \varepsilon \ge \varepsilon > 0$, so $A_\varepsilon \succ 0$; moreover $B_\varepsilon - A_\varepsilon = B - A \succeq 0$, so $0 \prec A_\varepsilon \preceq B_\varepsilon$.
60. Applying step 56 to $A_\varepsilon$ and $B_\varepsilon$ yields $A_\varepsilon^r \preceq B_\varepsilon^r$ for every $\varepsilon > 0$.
61. Write unitary diagonalizations $A = U \operatorname{diag}(\alpha_1, \dots, \alpha_n) U^*$ and $B = V \operatorname{diag}(\beta_1, \dots, \beta_n) V^*$ with $\alpha_j \ge 0$ and $\beta_j \ge 0$.
62. Because $I = U I U^* = V I V^*$, we have exact simultaneous diagonalizations $A_\varepsilon = U \operatorname{diag}(\alpha_1 + \varepsilon, \dots, \alpha_n + \varepsilon) U^*$ and $B_\varepsilon = V \operatorname{diag}(\beta_1 + \varepsilon, \dots, \beta_n + \varepsilon) V^*$.
63. Hence $A_\varepsilon^r = U \operatorname{diag}((\alpha_1 + \varepsilon)^r, \dots, (\alpha_n + \varepsilon)^r) U^*$ and $B_\varepsilon^r = V \operatorname{diag}((\beta_1 + \varepsilon)^r, \dots, (\beta_n + \varepsilon)^r) V^*$.
64. Because $r > 0$ is strictly positive, the function $t \mapsto t^r$ is continuous on $[0, \infty)$ including at $t = 0$ (where $0^r = 0$), so $(\alpha_j + \varepsilon)^r \to \alpha_j^r$ and $(\beta_j + \varepsilon)^r \to \beta_j^r$ as $\varepsilon \downarrow 0$ for every $j \in \{1, \dots, n\}$.
65. Therefore $A_\varepsilon^r \to A^r$ and $B_\varepsilon^r \to B^r$ entrywise as $\varepsilon \downarrow 0$.
66. For every $v \in \mathbb{C}^n$, passing to the limit $\varepsilon \downarrow 0$ in $\langle v, (B_\varepsilon^r - A_\varepsilon^r) v \rangle \ge 0$ (step 60) yields $\langle v, (B^r - A^r) v \rangle \ge 0$, proving $A^r \preceq B^r$.
67. Notice that step 64 crucially uses $r > 0$: if $r = 0$ and $A$ is singular while $B$ is nonsingular, $0^0$ is discontinuous at $0$ and $A_\varepsilon^0 = I$ does not reflect the nullspace of $A$, which is why the theorem statement restricts to $r \in (0, 1]$ on semidefinite matrices.
68. Notice also that step 10 ($r = 1/2$) is actually recovered as a special case of steps 22-40 with $r = 0, s = 1$, because $B^0 = I$ and $A^0 = I$ give $X = (I \cdot I)(A^{1/2} B^{-1/2})$ with $\|A^{1/2} B^{-1/2}\| \le 1$ directly from $B^{-1/2} A B^{-1/2} \preceq I$; the independent proof in steps 10-20 confirms the base step cleanly as well.
69. In particular, the entire chain relies only on finite-dimensional unitary diagonalization, congruence, adjoint norm symmetry, and $\rho(X) \le \|X\|$, never assuming $AB = BA$ and never invoking integral representations.
70. This completes the proof that $0 \preceq A \preceq B$ implies $A^r \preceq B^r$ for all $r \in (0, 1]$.
