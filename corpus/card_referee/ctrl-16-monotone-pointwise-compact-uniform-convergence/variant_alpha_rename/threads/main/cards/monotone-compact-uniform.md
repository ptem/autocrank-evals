+++
title = "Uniform convergence of monotone pointwise limits on arbitrary compact spaces"
kind = "claim"
+++

## Statement

Let $X$ be a compact topological space (not assumed Hausdorff), and let $(h_n)_{n \ge 1}$ be a sequence of continuous functions $h_n : X \to \mathbb{R}$ converging pointwise to a continuous function $h : X \to \mathbb{R}$ such that $h_n(x) \ge h_{n+1}(x)$ for all $x \in X$ and all $n \ge 1$.
Then $(h_n)$ converges uniformly to $h$ on $X$.

## Proof

If $X = \emptyset$, uniform convergence holds vacuously. Assume $X \neq \emptyset$.
Set $r_n = h_n - h : X \to \mathbb{R}$ for each $n \ge 1$. Each $r_n$ is continuous, and for every $x \in X$ the sequence $(r_n(x))_{n \ge 1}$ is nonincreasing with limit $0$, so $r_n(x) \ge 0$ for all $x \in X$ and $n \ge 1$.
Fix $\delta > 0$. For each $n \ge 1$, the set $V_n = r_n^{-1}((-\infty, \delta)) = \{x \in X : r_n(x) < \delta\}$ is open in $X$ by continuity of $r_n$.
Because $r_{n+1}(x) \le r_n(x)$ for every $x \in X$, we have $V_1 \subseteq V_2 \subseteq V_3 \subseteq \dots$.
For every $x \in X$, $\lim_{n \to \infty} r_n(x) = 0 < \delta$ implies $x \in V_n$ for some $n \ge 1$, so $\{V_n : n \ge 1\}$ is an open cover of $X$.
By compactness of $X \neq \emptyset$, there exists a nonempty finite subcover $X = V_{n_1} \cup \dots \cup V_{n_m}$; setting $M = \max(n_1, \dots, n_m)$ gives $X = V_M$ by nestedness.
Therefore, for all $n \ge M$ and all $x \in X$, $0 \le r_n(x) \le r_M(x) < \delta$, so $|h_n(x) - h(x)| < \delta$ and $h_n \to h$ uniformly on $X$.
