+++
title = "Bijection between labeled trees and length-(n-2) vertex sequences"
kind = "claim"

[[checks]]
id = "check-tree-code-bijection"
kind = "sanity"
path = "checks/check-tree-code-bijection.py"
+++

## Statement

For every integer $n \ge 2$, let $\mathcal{T}_n$ be the set of labeled trees on vertex set $V_n = \{0, 1, \dots, n-1\}$. Define $\Phi_n : \mathcal{T}_n \to V_n^{n-2}$ by setting $T^{(1)} := T$ and, for $j = 1, \dots, n-2$, letting $u_j$ be the smallest-labeled leaf of $T^{(j)}$, recording its unique neighbor $s_j$ in $T^{(j)}$, and setting $T^{(j+1)} := T^{(j)} - u_j$. Then $\Phi_n$ is a bijection, and consequently $|\mathcal{T}_n| = n^{n-2}$.

## Proof

1. First verify that $\Phi_n$ is well-defined and determines vertex degrees. Every tree on $m \ge 2$ vertices has $m - 1$ edges and sum of degrees $2m - 2$ with every degree at least $1$, so by the pigeonhole principle at least two vertices have degree $1$ (leaves). Deleting a leaf preserves connectedness and acyclicity, so each $T^{(j)}$ ($1 \le j \le n-1$) is a tree on $n - j + 1 \ge 2$ vertices with a well-defined smallest leaf $u_j$ and unique neighbor $s_j$, leaving a single edge $T^{(n-1)}$ on two vertices.
2. For any tree $T \in \mathcal{T}_n$ and any vertex $v \in V_n$, we claim that $\deg_T(v)$ equals $1$ plus the number of occurrences of $v$ in $\Phi_n(T) = (s_1, \dots, s_{n-2})$. Indeed, each time $v$ is recorded as $s_j$, its degree drops by $1$ when $u_j$ is deleted; once $v$ is itself deleted as a leaf (or survives into the final $2$-vertex edge $T^{(n-1)}$), its remaining degree is exactly $1$ and it is never recorded again. Applying the same observation to each subtree $T^{(j)}$ gives, for every $v \in V(T^{(j)})$, $\deg_{T^{(j)}}(v) = 1 + |\{i \in \{j, \dots, n-2\} : s_i = v\}|$.
3. Define the inverse map $\Psi_n : V_n^{n-2} \to \mathcal{T}_n$ as follows. Given $s = (s_1, \dots, s_{n-2}) \in V_n^{n-2}$, initialize active vertices $A_1 := V_n$ and degree counters $d^{(1)}(v) := 1 + |\{i \in \{1, \dots, n-2\} : s_i = v\}|$. For $j = 1, \dots, n-2$, let $u_j$ be the smallest element of $A_j$ with $d^{(j)}(u_j) = 1$, add the undirected edge $\{u_j, s_j\}$, remove $u_j$ from $A_j$ to form $A_{j+1}$, and decrement $d^{(j)}(s_j)$ by $1$ to form $d^{(j+1)}$. Finally, add the edge between the two remaining vertices in $A_{n-1}$.
4. To verify that $\Psi_n(s)$ is well-defined and produces a tree, maintain by induction on $j \in \{1, \dots, n-1\}$ that (a) $|A_j| = n - j + 1$, (b) every entry of the suffix $(s_j, \dots, s_{n-2})$ lies in $A_j$, and (c) for every $v \in A_j$, $d^{(j)}(v) = 1 + |\{i \ge j : s_i = v\}|$. These hold trivially at $j = 1$. Assuming (a)–(c) at step $j \le n-2$, we have $\sum_{v \in A_j} (d^{(j)}(v) - 1) = n - j - 1 < |A_j| - 1$, so at least two vertices of $A_j$ have $d^{(j)}(v) = 1$. In particular, $u_j \in A_j$ exists, does not appear in $(s_j, \dots, s_{n-2})$ (hence $u_j \ne s_j$ and (b) is preserved for $A_{j+1} = A_j \setminus \{u_j\}$), and decrementing $d^{(j)}(s_j)$ preserves (c) at $j + 1$. Reversing the construction starts with the single edge on $A_{n-1}$ and iteratively attaches each $u_j \notin A_{j+1}$ by a single edge to $s_j \in A_{j+1}$, so $\Psi_n(s)$ is a connected acyclic graph (a tree) on $V_n$.
5. Comparing Step 2 and Step 3 shows inductively for $j = 1, \dots, n-2$ that when $s = \Phi_n(T)$, the active set $A_j$ equals $V(T^{(j)})$ and $d^{(j)}$ coincides with $\deg_{T^{(j)}}$, so $\Psi_n$ selects the exact same vertex $u_j$ and reconstructs every edge of $T$; thus $\Psi_n(\Phi_n(T)) = T$.
6. Conversely, for any $s \in V_n^{n-2}$, in the tree $T = \Psi_n(s)$ the degree of each vertex $v$ in the subtree induced on $A_j$ equals $d^{(j)}(v)$ by construction (every earlier edge $\{u_i, s_i\}$ for $i < j$ left $A_j$ at $u_i$), so at step $j$ the smallest leaf of $T^{(j)}$ is precisely $u_j$ with unique neighbor $s_j$. Hence $\Phi_n(\Psi_n(s)) = s$. Therefore $\Phi_n$ is a bijection and $|\mathcal{T}_n| = |V_n^{n-2}| = n^{n-2}$.
