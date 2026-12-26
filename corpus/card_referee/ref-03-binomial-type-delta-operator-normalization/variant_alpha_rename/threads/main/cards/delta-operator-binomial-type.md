+++
title = "Characterization of polynomial sequences of binomial type via shift-invariant operators"
kind = "claim"
+++

## Statement

Let $F$ be a field of characteristic $0$, and let $\{q_m(t)\}_{m \ge 0}$ be a sequence in $F[t]$ with $q_0(t) = 1$ and $\deg q_m = m$ for every $m \ge 0$.
Suppose there exists an $F$-linear operator $D : F[t] \to F[t]$ such that (a) $D(t)$ is a nonzero constant, (b) $D$ commutes with every translation operator $(T^\alpha f)(t) = f(t + \alpha)$ for $\alpha \in F$, and (c) $D q_m(t) = m q_{m-1}(t)$ for all $m \ge 1$.
Then $\{q_m(t)\}_{m \ge 0}$ is of binomial type: $q_m(t + s) = \sum_{r=0}^m \binom{m}{r} q_r(t) q_{m-r}(s)$ for all $m \ge 0$.

## Proof

Because $\deg q_m = m$, the polynomials $q_0(t), \dots, q_m(t)$ form an $F$-basis for the space of polynomials of degree at most $m$.
Hence for fixed $s \in F$ and any $m \ge 0$, there exist unique scalars $b_{m,r}(s) \in F$ such that $q_m(t + s) = \sum_{r=0}^m b_{m,r}(s) q_r(t)$.
Applying $D^j$ with respect to $t$ and using translation-invariance $D^j T^s = T^s D^j$ together with $D^j q_\ell = \frac{\ell!}{(\ell-j)!} q_{\ell-j}$ (for $j \le \ell$, and $0$ otherwise), we obtain:
$$\frac{m!}{(m-j)!} q_{m-j}(t + s) = \sum_{r=j}^m b_{m,r}(s) \frac{r!}{(r-j)!} q_{r-j}(t).$$
Evaluating this identity at $t = 0$ isolates the $r = j$ term on the right-hand side and yields $\frac{m!}{(m-j)!} q_{m-j}(s) = j! b_{m,j}(s)$.
Therefore $b_{m,j}(s) = \binom{m}{j} q_{m-j}(s)$, giving $q_m(t + s) = \sum_{r=0}^m \binom{m}{r} q_r(t) q_{m-r}(s)$.
