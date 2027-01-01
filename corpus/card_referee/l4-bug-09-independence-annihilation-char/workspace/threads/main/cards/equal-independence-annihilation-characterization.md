+++
title = "Characterization of graphs with equal independence and annihilation numbers"
kind = "claim"
deps = ["degree-annihilation-critical-def", "independence-at-most-annihilation", "critical-set-residual-expansion"]

[[checks]]
id = "check-bipartite-independence-annihilation"
kind = "sanity"
path = "checks/check-bipartite-independence-annihilation.py"
description = "Sanity check testing the characterization alpha(G) = a(G) and a(G) >= n/2 <=> alpha'(G) = a(G) on trees, even cycles, and random bipartite graphs"
+++

## Statement

Let $G = (V, E)$ be a finite simple graph on $n \ge 1$ vertices with annihilation number $a(G) \ge n/2$. Then $\alpha(G) = a(G)$ if and only if $\alpha'(G) = a(G)$.

## Proof

1. First prove the sufficiency direction ($\Leftarrow$): assume $\alpha'(G) = a(G)$.
2. By `independence-at-most-annihilation`, we have the chain of inequalities $\alpha'(G) \le \alpha(G) \le a(G)$.
3. Since the two outer quantities are equal ($\alpha'(G) = a(G)$), the middle quantity is forced to satisfy $\alpha(G) = a(G)$.
4. Now prove the necessity direction ($\Rightarrow$): assume that $a(G) \ge n/2$ and $\alpha(G) = a(G)$.
5. Choose a critical independent set $I_c \subseteq V$ of maximum cardinality $|I_c| = \alpha'(G)$.
6. By part (1) of `critical-set-residual-expansion`, there exists a maximum independent set $I^*$ of $G$ with $I_c \subseteq I^*$ and $|I^*| = \alpha(G) = a(G)$.
7. Define the residual induced subgraph $H := G - (I_c \cup N_G(I_c))$, and set $n_H := |V(H)|$ and $m_H := |E(H)|$.
8. Observe that if $V(H) = \emptyset$, then every vertex of $G$ lies in $I_c \cup N_G(I_c)$, so $I^* \subseteq V \setminus N_G(I_c) = I_c$, forcing $I^* = I_c$ and hence $\alpha'(G) = |I_c| = |I^*| = a(G)$.
9. Assume for contradiction that $\alpha'(G) < a(G)$, so $I^* \setminus I_c$ is nonempty and therefore $V(H)$ is nonempty ($n_H \ge 1$).
10. By part (1) of `critical-set-residual-expansion`, the independence number of $H$ satisfies $\alpha(H) = \alpha(G) - |I_c| = a(G) - |I_c|$.
11. By part (3) of `critical-set-residual-expansion`, since $V(H) \neq \emptyset$, we have the strict inequality $\alpha(H) < n_H / 2$.
12. On the other hand, because $I_c$ is a critical independent set, comparing with the empty independent set $\emptyset$ gives $|I_c| - |N_G(I_c)| = d_c(G) \ge 0$, so $|N_G(I_c)| \le |I_c|$.
13. Compute the vertex count of the residual subgraph $H$: $n_H = n - |I_c| - |N_G(I_c)|$.
14. Next count the edges removed when deleting $I_c \cup N_G(I_c)$ from $G$: every edge incident to $I_c$ has its other endpoint in $N_G(I_c)$, while any edge between $N_G(I_c)$ and $V(H)$ or within $N_G(I_c)$ is also deleted, so $m - m_H = \sum_{v \in I_c} \deg_G(v) + e(N_G(I_c), V(H)) + e(N_G(I_c))$, where $e(A, B)$ counts edges between $A$ and $B$ and $e(A)$ counts edges inside $A$.
15. In particular, for every vertex $w \in V(H)$, its degree in $H$ satisfies $\deg_H(w) = \deg_G(w) - |N_G(w) \cap N_G(I_c)| \le \deg_G(w)$.
16. Summing $\deg_H(w)$ over the independent set $J^* := I^* \setminus I_c \subseteq V(H)$ of size $|J^*| = \alpha(H)$ gives $\sum_{w \in J^*} \deg_H(w) \le m_H$, confirming $\alpha(H) \le a(H)$ (also guaranteed directly by `independence-at-most-annihilation` applied to $H$).
17. Now compare the hypothesis $a(G) \ge n/2$ with the cardinality of $V(H)$ using step 12 and step 13: combining $a(G) \ge n/2$ with $|N_G(I_c)| \le |I_c|$ gives $\alpha(H) = a(G) - |I_c| \ge \frac{n}{2} - |I_c| = \frac{n - 2|I_c|}{2} \ge \frac{n - |I_c| - |N_G(I_c)|}{2} = \frac{n_H}{2}.$
18. Notice that step 17 forces $\alpha(H) \ge n_H / 2$.
19. Comparing step 18 ($\alpha(H) \ge n_H / 2$) directly against step 11 ($\alpha(H) < n_H / 2$) produces an immediate contradiction.
20. Therefore $V(H)$ cannot be nonempty, so $V(H) = \emptyset$ and step 8 yields $\alpha'(G) = a(G)$.
21. Combining steps 1–3 and steps 4–20 completes the proof of the equivalence.
