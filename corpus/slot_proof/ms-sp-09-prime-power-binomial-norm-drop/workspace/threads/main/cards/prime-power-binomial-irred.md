+++
title = "Prime-Power Binomial Irreducibility Criterion"
kind = "claim"
deps = ["main/prime-binomial-irred", "main/binomial-root-norm", "main/quadratic-square-obstruction"]
+++

## Statement
Let $K$ be a field, $p$ a prime, $r \ge 1$ an integer, and $a \in K^\times$. Assume $a \notin K^p$, and if $p = 2$ and $r \ge 2$ assume also $a \notin -4 K^4$. Then $X^{p^r} - a$ is irreducible over $K$.

## Proof
Induct on $r \ge 1$. For $r = 1$ this is the prime-degree criterion. For $r \ge 2$, let $\alpha$ be a root of $X^{p^{r-1}} - a$; by induction $[K(\alpha) : K] = p^{r-1}$, so $X^{p^r} - a$ is irreducible over $K$ iff $X^p - \alpha$ is irreducible over $K(\alpha)$, i.e., $\alpha \notin K(\alpha)^p$. Suppose $\alpha = \gamma^p$ for some $\gamma \in K(\alpha)$. If $p$ is odd, taking $N_{K(\alpha)/K}$ gives $a = (-1)^{p^{r-1}+1} a = N(\gamma)^p \in K^p$, contradiction. If $p = 2$ and $r = 2$, quadratic square-root obstruction gives $a \in -4 K^4$, contradiction. If $p = 2$ and $r \ge 3$, set $\alpha_1 := \alpha^{2^{r-2}}$ so $\alpha_1^2 = a$ and $X^{2^{r-2}} - \alpha_1$ is the minimal polynomial of $\alpha$ over $K(\alpha_1)$; taking the relative norm $N_{K(\alpha)/K(\alpha_1)}$ gives $-\alpha_1 = (-1)^{2^{r-2}+1}\alpha_1 = N_{K(\alpha)/K(\alpha_1)}(\gamma)^2 \in K(\alpha_1)^2$, and quadratic square-root obstruction yields $a \in -4 K^4$, contradiction.
