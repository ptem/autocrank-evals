+++
title = "Double-Coset Restriction-Induction Formula"
kind = "claim"
deps = []
+++

## Statement
For subgroups $H, K \le G$ and a representation $W$ of $H$, $\operatorname{Res}_K^G \operatorname{Ind}_H^G W \cong \bigoplus_{s \in K \backslash G / H} \operatorname{Ind}_{K \cap s H s^{-1}}^K (W^s)$.

## Proof
Decompose $G$ into $(K, H)$-double cosets $K s H$ and track the $K$-action on each coset orbit.
