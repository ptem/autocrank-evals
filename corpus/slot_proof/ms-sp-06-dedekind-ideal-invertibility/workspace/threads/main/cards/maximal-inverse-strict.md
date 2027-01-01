+++
title = "Strict Enlargement by Inverse of a Maximal Ideal"
kind = "claim"
deps = []
+++

## Statement
If $R$ is an integral domain with ACC on ideals in which every nonzero prime ideal is maximal, then $\mathfrak{p}^{-1} := \{x \in K : x\mathfrak{p} \subseteq R\}$ strictly contains $R$ for every nonzero prime ideal $\mathfrak{p} \subset R$.

## Proof
Pick nonzero $a \in \mathfrak{p}$ and a minimal-length product $\mathfrak{p}_1 \cdots \mathfrak{p}_r \subseteq (a) \subseteq \mathfrak{p}$. Then some $\mathfrak{p}_i \subseteq \mathfrak{p}$, so $\mathfrak{p}_i = \mathfrak{p}$ by maximality, and minimality gives $b \in \prod_{j \neq i} \mathfrak{p}_j \setminus (a)$, whence $b/a \in \mathfrak{p}^{-1} \setminus R$.
