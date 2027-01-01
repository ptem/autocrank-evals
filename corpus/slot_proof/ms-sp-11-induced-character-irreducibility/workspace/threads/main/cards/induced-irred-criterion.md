+++
title = "Irreducibility Criterion for Induced Representations"
kind = "claim"
deps = ["main/induction-adjunction-formula", "main/double-coset-decomp", "main/nonneg-character-sum"]
+++

## Statement
Let $(W, \rho)$ be a nonzero finite-dimensional complex representation of $H \le G$ with character $\psi$. Then $\operatorname{Ind}_H^G W$ is irreducible if and only if $W$ is irreducible and for every $s \in G \setminus H$, the representations $\operatorname{Res}_{H_s}^H W$ and $W^s$ of $H_s := H \cap s H s^{-1}$ have no common irreducible constituent (equivalently $\langle \psi|_{H_s}, \psi^s \rangle_{H_s} = 0$).

## Proof
By adjunction and the double-coset decomposition, $\langle \operatorname{Ind}_H^G \psi, \operatorname{Ind}_H^G \psi \rangle_G = \langle \psi, \psi \rangle_H + \sum_{s \in (H\backslash G/H)\setminus\{H\}} \langle \psi|_{H_s}, \psi^s \rangle_{H_s}$, which equals $1$ iff $\langle \psi, \psi \rangle_H = 1$ and every off-trivial double-coset term vanishes.
