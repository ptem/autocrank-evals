+++
title = "Base-change compatibility and injective descent for convolution-power annihilation"
kind = "claim"
deps = ["finite-free-hopf-algebra-def"]
+++

## Statement

Let $R$ be a commutative ring with $1$, let $A$ be a finite free commutative-algebra Hopf algebra of rank $n \ge 1$ over $R$, and let $\rho : R \to S$ be a homomorphism of commutative rings.
1. The base change $A_S := A \otimes_R S$ is a finite free commutative-algebra Hopf algebra of rank $n$ over $S$, and $[k]_{A_S} = [k]_A \otimes_R \mathrm{id}_S$ for every $k \ge 0$.
2. If $\rho : R \to S$ is **injective** and $[n]_{A_S} = \eta_S \circ \varepsilon_S$, then $[n]_A = \eta_A \circ \varepsilon_A$.
3. If $R$ is reduced, then the canonical map $R \to \prod_{\mathfrak{p} \text{ min}} \kappa(\mathfrak{p})$ is injective.

## Proof

1. For part (1), because $A \cong R^n$ as an $R$-module, $A_S \cong S^n$ is free of rank $n$ over $S$, and tensoring $\mu, \eta, \Delta, \varepsilon, S$ with $\mathrm{id}_S$ over $R$ satisfies all Hopf-algebra axioms by functoriality of $- \otimes_R S$.
2. Moreover, for $k = 0$, $[0]_{A_S} = \eta_S \circ \varepsilon_S = (\eta_A \circ \varepsilon_A) \otimes_R \mathrm{id}_S$; by induction on $k \ge 1$, $[k]_{A_S} = \mu_S \circ ([k-1]_{A_S} \otimes_S \mathrm{id}_{A_S}) \circ \Delta_S = ([k-1]_A * \mathrm{id}_A) \otimes_R \mathrm{id}_S = [k]_A \otimes_R \mathrm{id}_S$.
3. For part (2), choose an $R$-module basis $e_1, \dots, e_n$ of $A$, so $e_1 \otimes 1, \dots, e_n \otimes 1$ is an $S$-module basis of $A_S$.
4. Write the $R$-linear map $\Psi := [n]_A - \eta_A \circ \varepsilon_A : A \to A$ as an $n \times n$ matrix $(c_{ij}) \in M_n(R)$ in the basis $e_1, \dots, e_n$.
5. By part (1), the matrix of $\Psi_S = [n]_{A_S} - \eta_S \circ \varepsilon_S$ in the basis $e_1 \otimes 1, \dots, e_n \otimes 1$ is $(\rho(c_{ij})) \in M_n(S)$.
6. Assuming $\Psi_S = 0$ gives $\rho(c_{ij}) = 0$ for all $i, j$; because $\rho : R \to S$ is injective, this forces $c_{ij} = 0$ for all $i, j$, hence $\Psi = 0$ and $[n]_A = \eta_A \circ \varepsilon_A$.
7. For part (3), the kernel of $R \to \prod_{\mathfrak{p} \text{ min}} R_\mathfrak{p}$ equals $\bigcap_{\mathfrak{p} \text{ min}} \ker(R \to R_\mathfrak{p})$; when $R$ is reduced, every minimal prime $\mathfrak{p}$ satisfies $\mathfrak{p} R_\mathfrak{p} = 0$, so $R_\mathfrak{p} = \kappa(\mathfrak{p})$ and the kernel equals $\bigcap_{\mathfrak{p} \text{ min}} \mathfrak{p} = \sqrt{(0)} = (0)$, proving injectivity.
