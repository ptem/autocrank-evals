+++
title = "Characterization of polynomial sequences of binomial type via shift-invariant operators"
kind = "claim"
+++

## Statement

Let $K$ be a field of characteristic $0$, and let $\{p_n(x)\}_{n \ge 0}$ be a sequence in $K[x]$ with $p_0(x) = 1$ and $\deg p_n = n$ for every $n \ge 0$.
Suppose there exists a $K$-linear operator $Q : K[x] \to K[x]$ such that (a) $Q(x)$ is a nonzero constant, (b) $Q$ commutes with every shift operator $(E^a f)(x) = f(x + a)$ for $a \in K$, and (c) $Q p_n(x) = n p_{n-1}(x)$ for all $n \ge 1$.
Then $\{p_n(x)\}_{n \ge 0}$ is of binomial type: $p_n(x + y) = \sum_{k=0}^n \binom{n}{k} p_k(x) p_{n-k}(y)$ for all $n \ge 0$.

## Proof

Because $\deg p_n = n$, the polynomials $p_0(x), \dots, p_n(x)$ form a $K$-basis for the space of polynomials of degree at most $n$.
Hence for fixed $y \in K$ and any $n \ge 0$, there exist unique scalars $c_{n,k}(y) \in K$ such that $p_n(x + y) = \sum_{k=0}^n c_{n,k}(y) p_k(x)$.
Applying $Q^j$ with respect to $x$ and using shift-invariance $Q^j E^y = E^y Q^j$ together with $Q^j p_m = \frac{m!}{(m-j)!} p_{m-j}$ (for $j \le m$, and $0$ otherwise), we obtain:
$$\frac{n!}{(n-j)!} p_{n-j}(x + y) = \sum_{k=j}^n c_{n,k}(y) \frac{k!}{(k-j)!} p_{k-j}(x).$$
Evaluating this identity at $x = 0$ isolates the $k = j$ term on the right-hand side and yields $\frac{n!}{(n-j)!} p_{n-j}(y) = j! c_{n,j}(y)$.
Therefore $c_{n,j}(y) = \binom{n}{j} p_{n-j}(y)$, giving $p_n(x + y) = \sum_{k=0}^n \binom{n}{k} p_k(x) p_{n-k}(y)$.
