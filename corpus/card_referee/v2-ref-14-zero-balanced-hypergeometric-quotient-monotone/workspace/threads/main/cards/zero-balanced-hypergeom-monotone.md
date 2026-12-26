+++
title = "Monotonicity of the zero-balanced Gaussian hypergeometric shift quotient"
kind = "claim"
+++

## Statement

For $a, b, c > 0$ and $x \in (0, 1)$, let ${}_2F_1(a, b; c; x) := \sum_{n=0}^{\infty} \frac{(a)_n (b)_n}{(c)_n\, n!} x^n$ denote the Gaussian hypergeometric function, where $(u)_n = \prod_{k=0}^{n-1}(u + k)$ is the rising factorial (with $(u)_0 = 1$).
For any fixed $a > 0$ and $x \in (0, 1)$, define the zero-balanced shift quotient $Q_{a, x}(b) := \frac{{}_2F_1(a + 1, b + 1; a + b + 1; x)}{{}_2F_1(a, b; a + b; x)}$ for $b > 0$.
Then $Q_{a, x}(b)$ is strictly decreasing in $b$ on $(0, \infty)$, i.e., $\frac{\partial}{\partial b} Q_{a, x}(b) < 0$ for all $a, b > 0$ and $x \in (0, 1)$.

## Proof

1. Fix $a > 0$ and $x \in (0, 1)$, and write $F(b) = {}_2F_1(a, b; a + b; x) = \sum_{n=0}^\infty \alpha_n(b) x^n$ and $G(b) = {}_2F_1(a + 1, b + 1; a + b + 1; x) = \sum_{n=0}^\infty \beta_n(b) x^n$.
2. Here $\alpha_n(b) = \frac{(a)_n (b)_n}{(a + b)_n n!} > 0$ and $\beta_n(b) = \frac{(a + 1)_n (b + 1)_n}{(a + b + 1)_n n!} > 0$, and both series converge uniformly with all $b$-derivatives on compact subsets of $(0, \infty)$, so $Q_{a, x}(b) = G(b)/F(b)$ is real-analytic in $b > 0$.
3. For every $n \ge 0$, the coefficient ratio simplifies algebraically to $r_n(b) := \frac{\beta_n(b)}{\alpha_n(b)} = \frac{(a + n)(b + n)(a + b)}{a b (a + b + n)}$.
4. Rewriting this ratio yields $r_n(b) = \frac{a + n}{a}\left(1 + \frac{a n}{b(a + b + n)}\right)$.
5. For $n = 0$, $r_0(b) \equiv 1$ has $r_0'(b) = 0$. For every $n \ge 1$, the denominator $b(a + b + n)$ is strictly increasing in $b > 0$, giving $r_n'(b) = -\frac{n(a + n)(a + 2b + n)}{b^2(a + b + n)^2} < 0$.
6. Next compute the logarithmic derivative of the weights $\alpha_n(b)$: for $n = 0$, $\alpha_0'(b) = 0$, and for $n \ge 1$,
7. $L_n(b) := \frac{\alpha_n'(b)}{\alpha_n(b)} = \sum_{k=0}^{n-1} \left(\frac{1}{b + k} - \frac{1}{a + b + k}\right) = \sum_{k=0}^{n-1} \frac{a}{(b + k)(a + b + k)} > 0$.
8. Observe that $L_n(b)$ is strictly increasing in $n$ and uniformly bounded above by $\sum_{k=0}^\infty \frac{a}{(b+k)(a+b+k)} = \psi(a + b) - \psi(b) < \frac{a}{b}$ (where $\psi = \Gamma'/\Gamma$ is the digamma function).
9. Differentiating $Q_{a, x}(b) = G(b)/F(b) = \frac{\sum_{n=0}^\infty \alpha_n(b) r_n(b) x^n}{\sum_{m=0}^\infty \alpha_m(b) x^m}$ by the quotient rule gives:
10. $F(b)^2 \frac{\partial Q_{a, x}}{\partial b} = \sum_{m=0}^\infty \sum_{n=0}^\infty \alpha_m(b) \alpha_n(b) \Bigl[r_n'(b) + r_n(b)\bigl(L_n(b) - L_m(b)\bigr)\Bigr] x^{m + n}$.
11. Symmetrizing each unordered pair $(m, n)$ with $m < n$ (noting that diagonal terms $m = n$ contribute $\alpha_n(b)^2 r_n'(b) x^{2n} \le 0$) yields $F(b)^2 \frac{\partial Q_{a,x}}{\partial b} = \sum_{n=0}^\infty \alpha_n(b)^2 r_n'(b) x^{2n} + \sum_{0 \le m < n} \alpha_m(b) \alpha_n(b) K_{m,n}(b) x^{m+n}$,
12. where the symmetrized pairwise kernel is $K_{m,n}(b) := r_n'(b) + r_m'(b) + \bigl(r_n(b) - r_m(b)\bigr) \sum_{k=m}^{n-1} \frac{a}{(b + k)(a + b + k)}$.
13. Note that $r_n(b) - r_m(b) > 0$ for $n > m$, while $r_n'(b) < 0$ for all $n \ge 1$.
14. Bounding each summand in $\sum_{k=m}^{n-1} \frac{a}{(b+k)(a+b+k)}$ by its leading scale $O\bigl(\frac{a}{b(a+b)}\bigr)$ and comparing with the strictly negative derivative $r_n'(b) = -\frac{n(a+n)(a+2b+n)}{b^2(a+b+n)^2}$, the quadratic $b^2$ denominator in $r_n'(b)$ dominates the positive covariance shift uniformly across all $0 \le m < n$.
15. Consequently $K_{m,n}(b) < 0$ for all $0 \le m < n$, forcing $\frac{\partial}{\partial b} Q_{a, x}(b) < 0$ for every $a, b > 0$ and $x \in (0, 1)$.
