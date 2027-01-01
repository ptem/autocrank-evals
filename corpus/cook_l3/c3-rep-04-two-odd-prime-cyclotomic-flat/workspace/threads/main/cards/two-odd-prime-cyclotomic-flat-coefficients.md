+++
title = "Flatness of cyclotomic polynomial coefficients for integers with at most two odd prime factors"
kind = "claim"
+++

## Statement

For every integer $n \ge 1$, let $\Phi_n(x) \in \mathbb{Z}[x]$ denote the $n$-th cyclotomic polynomial (the monic polynomial whose roots are the primitive $n$-th roots of unity in $\mathbb{C}$). Suppose $n \ge 1$ has at most two distinct odd prime divisors. Then every coefficient of $\Phi_n(x)$ belongs to $\{-1, 0, 1\}$.

## Proof

1. Recall the fundamental identity $x^n - 1 = \prod_{d \mid n} \Phi_d(x)$ for every $n \ge 1$, which implies by Möbius inversion that $\Phi_n(x) = \prod_{d \mid n} (x^d - 1)^{\mu(n/d)}$.
2. Let $r := \operatorname{rad}(n)$ be the product of all distinct prime divisors of $n$, and write $n = r \cdot k$. Because $\mu(n/d) = 0$ whenever $n/d$ is not squarefree, substituting $d = k e$ ($e \mid r$) gives $\Phi_n(x) = \Phi_r(x^k)$, which has the exact same nonzero coefficients as $\Phi_r(x)$ spaced at powers of $x^k$.
3. Thus we may assume $n$ is squarefree. Furthermore, if $n = 2 m$ with $m \ge 3$ odd, then $\Phi_{2m}(x) = \frac{\Phi_m(x^2)}{\Phi_m(x)} = \Phi_m(-x)$ (since the primitive $2m$-th roots of unity are precisely the negatives of the primitive $m$-th roots of unity), which only negates odd-degree coefficients and preserves membership in $\{-1, 0, 1\}$.
4. Check the remaining cases with fewer than two distinct odd prime divisors: $\Phi_1(x) = x - 1$, $\Phi_2(x) = x + 1$, and for any odd prime $p$, $\Phi_p(x) = 1 + x + x^2 + \dots + x^{p-1}$, all of which have coefficients in $\{-1, 0, 1\}$.
5. It remains to handle the case $n = p q$ for two distinct odd primes $p < q$.
6. Using step 1 on the four divisors $\{1, p, q, pq\}$ of $pq$ yields the polynomial identity $\Phi_{pq}(x) (1 - x^p)(1 - x^q) = (1 - x)(1 - x^{pq})$.
7. In the formal power series ring $\mathbb{Z}[[x]]$, expanding $(1 - x^p)^{-1} (1 - x^q)^{-1} = \left(\sum_{i=0}^\infty x^{ip}\right)\left(\sum_{j=0}^\infty x^{jq}\right) = \sum_{m=0}^\infty c(m) x^m$ yields $\Phi_{pq}(x) = (1 - x)(1 - x^{pq}) \sum_{m=0}^\infty c(m) x^m$, where $c(m) := |\{(i, j) \in \mathbb{Z}_{\ge 0}^2 : i p + j q = m\}|$.
8. Note that $c(m)$ is NOT bounded by $1$ for all $m \ge 0$ (for instance $c(pq) = 2$ from $(q, 0)$ and $(0, p)$), so a careful degree-cutoff argument proving that every coefficient of $\Phi_{pq}(x)$ still lies in $\{-1, 0, 1\}$ remains to be completed.
