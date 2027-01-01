+++
title = "Almost uniform convergence from pointwise convergence on arbitrary sigma-finite spaces"
kind = "claim"
sources = ["ref-an#subadditivity"]
+++

## Statement

Let $(X, \Sigma, \mu)$ be a $\sigma$-finite positive measure space (allowing $\mu(X) = \infty$), and let $(f_n)_{n \ge 1}$ be a sequence of measurable real-valued functions on $X$ converging pointwise everywhere to a measurable function $f : X \to \mathbb{R}$. Then for every $\varepsilon > 0$, there exists a measurable set $E \in \Sigma$ with $\mu(E) < \varepsilon$ such that $f_n \to f$ uniformly on $X \setminus E$.

## Proof

1. For each pair of positive integers $k, m \ge 1$, define the measurable set
   $$A_{k, m} := \bigcup_{n=m}^\infty \left\{x \in X : |f_n(x) - f(x)| \ge \frac{1}{k}\right\}.$$
2. For each fixed $k \ge 1$, the sequence $(A_{k, m})_{m \ge 1}$ is decreasing ($A_{k, 1} \supseteq A_{k, 2} \supseteq \dots$). Moreover, because $f_n(x) \to f(x)$ for every $x \in X$, for each $x \in X$ there exists $N(x, k)$ such that $|f_n(x) - f(x)| < 1/k$ for all $n \ge N(x, k)$, hence $x \notin A_{k, N(x, k)}$. Therefore $\bigcap_{m=1}^\infty A_{k, m} = \emptyset$.
3. By continuity of the measure $\mu$ from above on the decreasing sequence $(A_{k, m})_{m \ge 1}$ with empty intersection, we have $\lim_{m \to \infty} \mu(A_{k, m}) = \mu(\emptyset) = 0$ for every $k \ge 1$.
4. Fix $\varepsilon > 0$. By Step 3, for each $k \ge 1$ choose an integer $m_k \ge 1$ such that $\mu(A_{k, m_k}) < \varepsilon / 2^k$, and set $E := \bigcup_{k=1}^\infty A_{k, m_k} \in \Sigma$. By Proposition 1.1 of `ref-an#subadditivity`, $\mu(E) \le \sum_{k=1}^\infty \mu(A_{k, m_k}) < \varepsilon$.
5. For any $x \in X \setminus E$ and any $k \ge 1$, we have $x \notin A_{k, m_k}$, meaning $|f_n(x) - f(x)| < 1/k$ for all $n \ge m_k$; thus $f_n \to f$ uniformly on $X \setminus E$.
