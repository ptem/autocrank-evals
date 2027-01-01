+++
title = "Induction-Restriction Adjunction and Character Formula"
kind = "claim"
deps = []
+++

## Statement
For any complex class functions $\psi$ on $H$ and $\chi$ on $G$, we have $\langle \operatorname{Ind}_H^G \psi, \chi \rangle_G = \langle \psi, \operatorname{Res}_H^G \chi \rangle_H$, and for every $x \in G$,
\[
(\operatorname{Ind}_H^G \psi)(x) = \frac{1}{|H|} \sum_{\substack{g \in G \\ g^{-1} x g \in H}} \psi(g^{-1} x g).
\]

## Proof
Immediate from the definition of induced representation on coset representatives.
