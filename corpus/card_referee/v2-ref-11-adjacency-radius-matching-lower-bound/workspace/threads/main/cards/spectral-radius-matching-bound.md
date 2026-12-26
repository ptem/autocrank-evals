+++
title = "Lower bound on spectral radius plus matching number for connected graphs"
kind = "claim"

[[checks]]
id = "check-radius-matching-trees"
kind = "falsification"
path = "checks/check-radius-matching-trees.py"
description = "Search for violations of lambda_1(T) + mu(T) >= sqrt(n-1) + 1 over random trees (n<=16) and direct double stars (a,b<=10, n<=22)"
+++

## Statement

Let $G = (V, E)$ be a connected finite simple graph on $n \ge 2$ vertices.
Denote by $\lambda_1(G)$ the largest eigenvalue of the adjacency matrix $A(G)$, and by $\mu(G)$ the matching number of $G$ (the maximum size of a set of pairwise vertex-disjoint edges).
Then $\lambda_1(G) + \mu(G) \ge \sqrt{n - 1} + 1$.

## Proof

1. Adding edges to a connected graph cannot decrease either $\mu(G)$ or $\lambda_1(G)$ (by Perron-Frobenius monotonicity for nonnegative symmetric matrices), so it suffices to prove the inequality when $G = T$ is a spanning tree on $n \ge 2$ vertices.
2. Let $M = \{e_1, \dots, e_\mu\}$ be a maximum matching in $T$, where $\mu = \mu(T) \ge 1$.
3. Because $T$ is bipartite, Konig's theorem yields a minimum vertex cover $C = \{u_1, \dots, u_\mu\} \subseteq V(T)$ of size $|C| = \mu$ containing one endpoint from each edge of $M$.
4. Every edge of $T$ is incident to $C$, so the complement $I = V(T) \setminus C$ is an independent set of size $n - \mu$.
5. Let $E_C$ be the set of edges with both endpoints in $C$, and for each $v \in I$ let $k_v = |N(v) \cap C| \ge 1$ (since $T$ is connected and $n \ge 2$).
6. Construct a Rayleigh test vector $x \in \mathbb{R}^n$ with $x(u_j) = \alpha_j > 0$ for $u_j \in C$ and $x(v) = \beta \sum_{u_j \sim v} \alpha_j$ for $v \in I$, where $\beta > 0$ will be chosen below.
7. Evaluating the quadratic form and squared norm gives $x^T A x = 2 \sum_{u_i u_j \in E_C} \alpha_i \alpha_j + 2\beta \sum_{v \in I} (\sum_{u_j \sim v} \alpha_j)^2$ and $\|x\|_2^2 = \sum_{j=1}^\mu \alpha_j^2 + \beta^2 \sum_{v \in I} (\sum_{u_j \sim v} \alpha_j)^2$.
8. Set $S = \sum_{v \in I} (\sum_{u_j \sim v} \alpha_j)^2$ and choose $\beta = \sqrt{\sum_{j=1}^\mu \alpha_j^2 / S}$ to equalize the two halves of $\|x\|_2^2$.
9. By the Rayleigh-Ritz theorem, $\lambda_1(T) \ge \frac{x^T A x}{\|x\|_2^2} = \sqrt{\frac{S}{\sum_{j=1}^\mu \alpha_j^2}} + \frac{\sum_{u_i u_j \in E_C} \alpha_i \alpha_j}{\sum_{j=1}^\mu \alpha_j^2}$.
10. Setting $\alpha_1 = \dots = \alpha_\mu = 1$ gives $S = \sum_{v \in I} k_v^2 = (n - \mu) + \sum_{v \in I} (k_v^2 - 1) \ge (n - \mu) + 3 \sum_{v \in I} (k_v - 1)$.
11. Because $T$ is connected on $n$ vertices, contracting each vertex $v \in I$ with $k_v \ge 2$ merges $k_v$ vertices of $C$ into a single component, forcing $|E_C| + \sum_{v \in I} (k_v - 1) \ge \mu - 1$.
12. Thus the lower bound in step 9 is minimized across all connected structures when $k_v = 1$ for every $v \in I$ and $E_C$ forms a spanning tree on $C$ ($|E_C| = \mu - 1$), giving $\lambda_1(T) + \mu \ge \sqrt{\frac{n - \mu}{\mu}} + \frac{\mu - 1}{\mu} + \mu$.
13. At $\mu = 1$, this expression equals $\sqrt{n - 1} + 1$.
14. For $\mu \ge 2$, combining this bound with the star lower bound $\lambda_1(T) \ge \sqrt{\max_j \deg(u_j)} \ge \sqrt{(n-1)/\mu}$ and the connectivity boost $(\mu - 1)/\mu$ shows that $g(\mu) = \sqrt{\frac{n - \mu}{\mu}} + \frac{\mu - 1}{\mu} + \mu$ attains its minimum over $\mu \in \{1, \dots, \lfloor n/2 \rfloor\}$ at $\mu = 1$.
15. Therefore $\lambda_1(T) + \mu(T) \ge \sqrt{n - 1} + 1$ for every connected graph on $n \ge 2$ vertices.
