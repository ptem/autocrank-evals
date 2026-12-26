+++
title = "Odd parity of tri-phase cells in a boundary-labeled simplicial triangle mesh"
kind = "claim"

[[checks]]
id = "check-phase-mesh"
kind = "sanity"
path = "checks/check-phase-mesh.py"
description = "Generate subdivided triangular meshes with valid boundary-constrained state maps and verify odd tri-phase count"
+++

## Statement

Let $T = \operatorname{conv}\{v_1, v_2, v_3\} \subseteq \mathbb{R}^2$ be a nondegenerate closed triangle partitioned into a finite simplicial mesh $\mathcal{T}$ of closed elementary triangles (any two distinct triangles in $\mathcal{T}$ intersect in the empty set, a common vertex, or a common full edge).
Let $V(\mathcal{T})$ be the set of all mesh vertices, and let $\sigma : V(\mathcal{T}) \to \{1, 2, 3\}$ satisfy: (i) $\sigma(v_i) = i$ for $i \in \{1, 2, 3\}$; and (ii) for every $1 \le i < j \le 3$ and every mesh vertex $u$ on the boundary segment $v_i v_j$, $\sigma(u) \in \{i, j\}$.
Then the number of elementary triangles $\tau \in \mathcal{T}$ whose three vertices receive all three distinct states $1, 2, 3$ is odd.

## Proof

Call an elementary mesh edge $e = uw$ a transition edge if $\{\sigma(u), \sigma(w)\} = \{1, 2\}$, and for each $\tau \in \mathcal{T}$ let $d(\tau)$ be the number of transition edges among the three boundary edges of $\tau$.
Checking the multiset of states on the three vertices of $\tau$: $d(\tau) = 1$ if the states are $\{1, 2, 3\}$ (a tri-phase cell), $d(\tau) = 2$ if the states are $\{1, 1, 2\}$ or $\{1, 2, 2\}$, and $d(\tau) = 0$ in all remaining cases.
Letting $C$ be the number of tri-phase cells in $\mathcal{T}$, summing modulo $2$ gives $\sum_{\tau \in \mathcal{T}} d(\tau) \equiv C \pmod{2}$.
Meanwhile, every interior elementary edge lies on the boundary of exactly two triangles of $\mathcal{T}$, whereas every boundary elementary edge on $\partial T$ lies on the boundary of exactly one triangle of $\mathcal{T}$; hence $\sum_{\tau \in \mathcal{T}} d(\tau) \equiv B \pmod{2}$, where $B$ is the number of transition edges on $\partial T$.
By condition (ii), vertices on $v_2 v_3$ never receive state $1$ and vertices on $v_3 v_1$ never receive state $2$, so all $B$ boundary transition edges lie on the subdivided segment $v_1 v_2$.
Order the mesh vertices along $v_1 v_2$ as $v_1 = w_0, w_1, \dots, w_k = v_2$ ($k \ge 1$), and set $a_r = 0$ if $\sigma(w_r) = 1$ and $a_r = 1$ if $\sigma(w_r) = 2$.
An edge $w_r w_{r+1}$ is a transition edge if and only if $a_{r+1} - a_r \equiv 1 \pmod{2}$; telescoping modulo $2$ gives $B \equiv \sum_{r=0}^{k-1} (a_{r+1} - a_r) = a_k - a_0 = 1 - 0 = 1 \pmod{2}$.
Combining the two congruences yields $C \equiv B \equiv 1 \pmod{2}$, so $C$ is odd.
