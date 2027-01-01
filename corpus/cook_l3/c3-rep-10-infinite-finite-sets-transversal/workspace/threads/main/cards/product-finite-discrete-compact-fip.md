+++
title = "Finite intersection property for closed subsets of an arbitrary product of finite discrete spaces"
kind = "claim"
+++

## Statement

Let $I$ be an arbitrary index set, and for each $i \in I$ let $A_i$ be a nonempty finite set endowed with the discrete topology. Let $P := \prod_{i \in I} A_i$ carry the product topology. If $\{C_\alpha\}_{\alpha \in \Lambda}$ is any family of closed subsets of $P$ with the finite intersection property (every finite intersection $C_{\alpha_1} \cap \dots \cap C_{\alpha_r}$ is nonempty), then $\bigcap_{\alpha \in \Lambda} C_\alpha$ is nonempty.

## Proof

1. Each finite discrete space $A_i$ is compact, so by the product compactness theorem for arbitrary products of compact topological spaces, $P = \prod_{i \in I} A_i$ is compact.
2. Suppose for contradiction that $\bigcap_{\alpha \in \Lambda} C_\alpha = \emptyset$.
3. Then the complements $U_\alpha := P \setminus C_\alpha$ ($\alpha \in \Lambda$) form an open cover of the compact space $P$.
4. Extracting a finite subcover $P = U_{\alpha_1} \cup \dots \cup U_{\alpha_r}$ and taking complements gives $C_{\alpha_1} \cap \dots \cap C_{\alpha_r} = \emptyset$, contradicting the finite intersection property.
