+++
title = "Equality of maximum matching size and minimum vertex cover size in bipartite graphs"
kind = "claim"

[[checks]]
id = "check-bipartite-duality"
kind = "falsification"
path = "checks/check-bipartite-duality.py"
+++

## Statement

Let $G = (A \sqcup B, E)$ be a finite simple bipartite graph with bipartition $(A, B)$. Let $\nu(G)$ be the maximum cardinality of a matching (a set of pairwise vertex-disjoint edges) in $G$, and let $\tau(G)$ be the minimum cardinality of a vertex cover (a subset $C \subseteq A \cup B$ meeting every edge of $E$). Then $\nu(G) = \tau(G)$.

## Proof

1. First verify weak duality $\nu(G) \le \tau(G)$. For any matching $M \subseteq E$ and any vertex cover $C \subseteq A \cup B$, every edge $e \in M$ must contain at least one vertex of $C$. Because the edges of $M$ are pairwise vertex-disjoint, these chosen vertices are distinct, so $|M| \le |C|$. Taking the maximum over $M$ and minimum over $C$ gives $\nu(G) \le \tau(G)$.
2. For the reverse inequality $\tau(G) \le \nu(G)$, let $M \subseteq E$ be a maximum matching ($|M| = \nu(G)$). Let $U \subseteq A$ be the set of vertices in $A$ not incident to any edge of $M$. Define $Z \subseteq A \cup B$ to be the set of all vertices reachable from $U$ by a simple $M$-alternating path: a simple path $v_0, v_1, \dots, v_k$ ($k \ge 0$) with $v_0 \in U$ such that $\{v_{2i}, v_{2i+1}\} \in E \setminus M$ and $\{v_{2i+1}, v_{2i+2}\} \in M$ whenever defined (so $U \subseteq Z$ via length-$0$ paths). Set
$$K := (A \setminus Z) \cup (B \cap Z).$$
3. We verify that $K$ is a vertex cover of $G$. Take any edge $e = \{a, b\} \in E$ with $a \in A$ and $b \in B$, and suppose $a \notin K$, meaning $a \in A \cap Z$. Pick a simple $M$-alternating path $P = (v_0, \dots, v_k = a)$ from $U$ to $a$; because $G$ is bipartite with $v_0 \in A$ and $a \in A$, $k$ is even.
   - Case (a): $e \notin M$. If $b$ already appears on $P$, then the prefix of $P$ ending at $b$ is a simple $M$-alternating path from $U$ to $b$, so $b \in Z$. Otherwise, appending $b$ along $e \in E \setminus M$ extends $P$ to a simple $M$-alternating path from $U$ to $b$ (since $k$ is even, the next edge must lie in $E \setminus M$), so again $b \in Z$. In both cases $b \in B \cap Z \subseteq K$.
   - Case (b): $e \in M$. Then $a$ is matched by $e$, so $a \notin U$ and hence $k \ge 2$ is even. The last edge $\{v_{k-1}, v_k\}$ of $P$ must belong to $M$; since $e = \{a, b\}$ is the unique edge of $M$ incident to $a$, we have $v_{k-1} = b$, so the prefix $(v_0, \dots, v_{k-1})$ puts $b \in B \cap Z \subseteq K$.
   Thus every edge of $G$ meets $K$.
4. We next show that every vertex $b \in B \cap Z$ is matched by $M$. Suppose for contradiction that some $b \in B \cap Z$ is $M$-unmatched, and let $P = (v_0, \dots, v_k = b)$ be a simple $M$-alternating path from $v_0 \in U$ to $b$. Because $v_0 \in A$ and $b \in B$, $k$ is odd, so $P$ begins and ends with edges in $E \setminus M$ between two $M$-unmatched endpoints. Replacing $M \cap E(P)$ by $E(P) \setminus M$ produces a valid matching of size $|M| + 1$, contradicting the maximality of $M$.
5. Finally, we prove $|K| \le |M|$. Every vertex $a \in A \setminus Z$ is matched by $M$ (since $U \subseteq Z$), and every vertex $b \in B \cap Z$ is matched by $M$ (by Step 4), so every vertex of $K$ is an endpoint of some edge of $M$. Moreover, no edge $e = \{a, b\} \in M$ can have BOTH endpoints in $K$ (i.e., $a \notin Z$ and $b \in Z$): if $b \in B \cap Z$, let $P = (v_0, \dots, v_k = b)$ ($k$ odd) be a simple $M$-alternating path from $U$ to $b$; if $a$ already appeared on $P$ then $a \in Z$, and otherwise extending $P$ along $e = \{b, a\} \in M$ yields a simple $M$-alternating path to $a$, again giving $a \in Z$, contradicting $a \notin Z$. Therefore each edge of $M$ contributes at most one vertex to $K$, so $\tau(G) \le |K| \le |M| = \nu(G)$.
6. Combining Steps 1 and 5 gives $\nu(G) = \tau(G)$.
