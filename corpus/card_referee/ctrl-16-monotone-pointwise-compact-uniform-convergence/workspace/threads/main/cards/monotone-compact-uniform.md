+++
title = "Uniform convergence of monotone pointwise limits on arbitrary compact spaces"
kind = "claim"
+++

## Statement

Let $K$ be a compact topological space (not assumed Hausdorff), and let $(f_n)_{n \ge 1}$ be a sequence of continuous functions $f_n : K \to \mathbb{R}$ converging pointwise to a continuous function $f : K \to \mathbb{R}$ such that $f_n(x) \ge f_{n+1}(x)$ for all $x \in K$ and all $n \ge 1$.
Then $(f_n)$ converges uniformly to $f$ on $K$.

## Proof

If $K = \emptyset$, uniform convergence holds vacuously. Assume $K \neq \emptyset$.
Set $g_n = f_n - f : K \to \mathbb{R}$ for each $n \ge 1$. Each $g_n$ is continuous, and for every $x \in K$ the sequence $(g_n(x))_{n \ge 1}$ is nonincreasing with limit $0$, so $g_n(x) \ge 0$ for all $x \in K$ and $n \ge 1$.
Fix $\varepsilon > 0$. For each $n \ge 1$, the set $U_n = g_n^{-1}((-\infty, \varepsilon)) = \{x \in K : g_n(x) < \varepsilon\}$ is open in $K$ by continuity of $g_n$.
Because $g_{n+1}(x) \le g_n(x)$ for every $x \in K$, we have $U_1 \subseteq U_2 \subseteq U_3 \subseteq \dots$.
For every $x \in K$, $\lim_{n \to \infty} g_n(x) = 0 < \varepsilon$ implies $x \in U_n$ for some $n \ge 1$, so $\{U_n : n \ge 1\}$ is an open cover of $K$.
By compactness of $K \neq \emptyset$, there exists a nonempty finite subcover $K = U_{n_1} \cup \dots \cup U_{n_m}$; setting $N = \max(n_1, \dots, n_m)$ gives $K = U_N$ by nestedness.
Therefore, for all $n \ge N$ and all $x \in K$, $0 \le g_n(x) \le g_N(x) < \varepsilon$, so $|f_n(x) - f(x)| < \varepsilon$ and $f_n \to f$ uniformly on $K$.
