+++
title = "Characteristic-free truncated polynomial expansion for higher derivations"
kind = "lemma"
deps = ["higher-derivation-hom-def"]
+++

## Statement

Let $k$ be a field of characteristic $p > 0$ and $A = k[w_1, \dots, w_n]$.
1. For every polynomial $f \in A$, there exist uniquely determined polynomials $f^{(\alpha)} \in A$ indexed by multi-indices $\alpha \in \mathbb{Z}_{\ge 0}^n$ with $|\alpha| \le \deg(f)$ such that in $A[z_1, \dots, z_n]$ one has the exact polynomial identity
$$f(w_1 + z_1, \dots, w_n + z_n) = f(w) + \sum_{i=1}^n \frac{\partial f}{\partial w_i}(w) z_i + \sum_{|\alpha| \ge 2} f^{(\alpha)}(w) z^\alpha.$$
2. Let $r \ge 2$, let $h \in A$, and suppose $\Psi : A \to A[t]/(t^{r+1})$ is the $k$-algebra homomorphism determined by $\Psi(w_i) = w_i + \sum_{j=1}^{r-1} a_{j,i} t^j + g_i t^r \pmod{t^{r+1}}$ with $a_{j,i}, g_i \in A$. If $a_{j,i} \in h A$ for every $1 \le j \le r - 1$ and $1 \le i \le n$, then the coefficient of $t^r$ in $\Psi(f)$ has the form
$$[\,t^r\,]\Psi(f) = \sum_{i=1}^n \frac{\partial f}{\partial w_i} g_i + h^2 V_r(f)$$
for an element $V_r(f) \in A$ depending only on $f$, $h$, and the lower-order coefficients $(a_{j,i})_{1 \le j \le r-1}$.

## Proof

1. By $k$-linearity of both sides of the expansion in part (1), it suffices to prove the identity when $f = w^\beta = w_1^{\beta_1} \cdots w_n^{\beta_n}$ is a single monomial.
2. Expanding $(w_1 + z_1)^{\beta_1} \cdots (w_n + z_n)^{\beta_n}$ by the binomial theorem over $\mathbb{Z}$ gives $\sum_{0 \le \alpha \le \beta} \left(\prod_{i=1}^n \binom{\beta_i}{\alpha_i}\right) w^{\beta - \alpha} z^\alpha$, where every integer binomial coefficient $\binom{\beta_i}{\alpha_i}$ reduces cleanly into the prime subfield of $k$ without dividing by factorials.
3. The $|\alpha| = 0$ term is $w^\beta = f(w)$.
4. For $|\alpha| = 1$ with $\alpha = e_i$, the coefficient of $z_i$ is $\binom{\beta_i}{1} w^{\beta - e_i} = \beta_i w^{\beta - e_i} = \frac{\partial f}{\partial w_i}(w)$.
5. Grouping the remaining terms $|\alpha| \ge 2$ yields part (1), and uniqueness of $f^{(\alpha)}$ follows from uniqueness of polynomial coefficients in $A[z_1, \dots, z_n]$.
6. For part (2), set $z_i(t) := \sum_{j=1}^{r-1} a_{j,i} t^j + g_i t^r \in t A[t]/(t^{r+1})$.
7. Because $\Psi : A \to A[t]/(t^{r+1})$ is a $k$-algebra homomorphism with $\Psi(w_i) = w_i + z_i(t)$, evaluating the polynomial identity of part (1) at $z = z(t)$ gives $\Psi(f) = f(w) + \sum_{i=1}^n \frac{\partial f}{\partial w_i} z_i(t) + \sum_{|\alpha| \ge 2} f^{(\alpha)}(w) z(t)^\alpha$ in $A[t]/(t^{r+1})$.
8. In the linear sum $\sum_{i=1}^n \frac{\partial f}{\partial w_i} z_i(t)$, the coefficient of $t^r$ is exactly $\sum_{i=1}^n \frac{\partial f}{\partial w_i} g_i$.
9. Consider any multi-index $\alpha$ with $d := |\alpha| \ge 2$, and write $z(t)^\alpha = \prod_{q=1}^d z_{i_q}(t)$.
10. Because every factor $z_{i_q}(t)$ has zero constant term ($t^0$-coefficient equal to $0$), any product of coefficients $\prod_{q=1}^d [t^{j_q}] z_{i_q}(t)$ contributing to $t^r$ must satisfy $j_1 + \dots + j_d = r$ with every $j_q \ge 1$.
11. Since $d \ge 2$ and every $j_q \ge 1$, every individual exponent satisfies $j_q \le r - (d - 1) \le r - 1$, so no $g_i$ coefficient enters $z(t)^\alpha$ at degree $t^r$.
12. Write $a_{j,i} = h u_{j,i}$ with $u_{j,i} \in A$ for all $1 \le j \le r - 1$ and $1 \le i \le n$.
13. Then every monomial contribution $\prod_{q=1}^d a_{j_q, i_q} = h^d \prod_{q=1}^d u_{j_q, i_q}$ carries a factor $h^d$ with $d \ge 2$, hence lies in $h^2 A$.
14. Summing $f^{(\alpha)}(w) h^{|\alpha|-2} \sum_{j_1 + \dots + j_{|\alpha|} = r} \prod_{q=1}^{|\alpha|} u_{j_q, i_q}$ over all $|\alpha| \ge 2$ produces an element $V_r(f) \in A$ depending only on $f$, $h$, and $(a_{j,i})_{1 \le j \le r-1}$ such that $[\,t^r\,]\Psi(f) = \sum_{i=1}^n \frac{\partial f}{\partial w_i} g_i + h^2 V_r(f)$.
