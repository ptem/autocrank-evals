+++
title = "Independence number, degree-sum annihilation number, and critical independence number"
kind = "definition"
+++

## Statement

Let $G = (V, E)$ be a finite simple graph with $n := |V| \ge 1$ vertices, $m := |E|$ edges, and vertex degrees arranged in nondecreasing order $d_1 \le d_2 \le \dots \le d_n$.
- The **independence number** $\alpha(G)$ is the maximum cardinality of an independent set $I \subseteq V$ (a subset containing no edge of $G$).
- The **annihilation number** $a(G)$ is the largest integer $k \in \{0, 1, \dots, n\}$ such that $\sum_{i=1}^k d_i \le m$.
- For any independent set $I \subseteq V$, write $N_G(I) := \{u \in V : \exists\, v \in I,\; uv \in E\}$ for its open neighborhood (disjoint from $I$). The **critical difference** of $G$ is $d_c(G) := \max \{|I| - |N_G(I)| : I \subseteq V \text{ independent}\}$ (note $d_c(G) \ge 0$ by taking $I = \emptyset$).
- An independent set $I \subseteq V$ is **critical** if $|I| - |N_G(I)| = d_c(G)$, and the **critical independence number** $\alpha'(G)$ is the maximum cardinality $|I|$ among all critical independent sets of $G$.
