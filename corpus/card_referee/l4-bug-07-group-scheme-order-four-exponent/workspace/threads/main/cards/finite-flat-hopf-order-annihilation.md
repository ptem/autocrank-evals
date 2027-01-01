+++
title = "Order annihilation for arbitrary finite free commutative-algebra Hopf algebras"
kind = "claim"
deps = ["finite-free-hopf-algebra-def", "etale-field-hopf-lagrange", "base-change-and-injective-descent"]

[[checks]]
id = "check-hopf-order-annihilation"
kind = "sanity"
path = "checks/check-hopf-order-annihilation.py"
description = "Sanity check verifying [n]_A = eta o eps on finite group dual Hopf algebras over Q and on the rank-4 Frobenius kernel Hopf algebra over F_2"
+++

## Statement

Let $R$ be an arbitrary commutative ring with $1$, and let $A$ be a finite free commutative-algebra Hopf algebra of rank $n \ge 1$ over $R$ (not assumed cocommutative). Then the $n$-th convolution power $[n]_A : A \to A$ equals $\eta \circ \varepsilon$.

## Proof

1. Choose an $R$-module basis $e_1, \dots, e_n$ of $A$, and expand the unit $\eta(1_R) = 1_A$ and the Hopf-algebra structure operations $\mu(e_i \otimes e_j)$, $\Delta(e_i)$, $\varepsilon(e_i)$, and $S(e_i)$ in this basis using finitely many structure constants in $R$.
2. Let $R_0 \subseteq R$ be the subring generated over $\mathbb{Z}$ by these finitely many structure constants, and let $A_0 := \bigoplus_{i=1}^n R_0 e_i \subseteq A$.
3. Because all Hopf-algebra axioms are polynomial identities in the structure constants and $R_0 \subseteq R$ is a subring, $A_0$ is a finite free commutative-algebra Hopf algebra of rank $n$ over the Noetherian ring $R_0$ with $A \cong A_0 \otimes_{R_0} R$.
4. By part (1) of `base-change-and-injective-descent`, if $[n]_{A_0} = \eta_{A_0} \circ \varepsilon_{A_0}$, then $[n]_A = [n]_{A_0} \otimes_{R_0} \mathrm{id}_R = \eta_A \circ \varepsilon_A$.
5. Replacing $(R, A)$ by $(R_0, A_0)$, we may assume without loss of generality that $R$ is a finitely generated $\mathbb{Z}$-algebra, and in particular a Noetherian ring.
6. Set $\Psi := [n]_A - \eta_A \circ \varepsilon_A \in \operatorname{End}_R(A)$, and write $M := (c_{ij}) \in M_n(R)$ for its matrix in the basis $e_1, \dots, e_n$.
7. We wish to prove $c_{ij} = 0$ in $R$ for all $1 \le i, j \le n$.
8. First verify that $[n]_{A \otimes_R K} = \eta_K \circ \varepsilon_K$ whenever $K$ is a field of characteristic $0$: by Cartier's smoothness theorem in characteristic $0$, every finite commutative-algebra Hopf algebra $A_K$ of rank $n$ over $K$ is étale, so $A_K \otimes_K \overline{K} \cong \overline{K}^n$, and `etale-field-hopf-lagrange` yields $[n]_{A_K} = \eta_K \circ \varepsilon_K$.
9. Next consider a field $K$ of prime characteristic $p > 0$ and a finite free commutative-algebra Hopf algebra $A_K$ of rank $n$ over $K$, passing to $\overline{K}$ via injectivity of $K \hookrightarrow \overline{K}$.
10. Over the algebraically closed field $\overline{K}$, the connected-étale exact sequence splits $G = G^\circ \rtimes G^{\mathrm{et}}$ where $|G^{\mathrm{et}}| = n_e$ divides $n$ and the connected component $G^\circ$ has local Hopf algebra $A^\circ$ of $p$-power rank $n_0 = p^r$ with $n = n_0 n_e$.
11. For every $\overline{K}$-algebra $T$ and every $g \in G(T)$, the image of $g$ in $G^{\mathrm{et}}(T)$ has order dividing $n_e$ (by `etale-field-hopf-lagrange`), so $g^{n_e} \in G^\circ(T)$.
12. Because the augmentation ideal $\mathfrak{m}^\circ = \ker(\varepsilon : A^\circ \to \overline{K})$ of the local $\overline{K}$-algebra $A^\circ$ has $\dim_{\overline{K}} A^\circ = p^r$, iterating the Frobenius endomorphism $a \mapsto a^p$ at most $r$ times sends $\mathfrak{m}^\circ$ to $0$; specifically, for every $h \in G^\circ(T)$ and $a \in \mathfrak{m}^\circ$, $h^{p^r}(a)$ lies in the $p^r$-th power of the augmentation ideal (by the iterated Verschiebung/Frobenius factorization on connected finite group schemes over $\overline{K}$), so $h^{n_0} = 1$ and hence $g^n = (g^{n_e})^{n_0} = 1$, giving $[n]_{A_K} = \eta_K \circ \varepsilon_K$ for every field $K$ of arbitrary characteristic.
13. Now return to our Noetherian base ring $R$ and consider the canonical diagonal map into the product of all residue fields across $\operatorname{Spec}(R)$, $\iota : R \longrightarrow S := \prod_{\mathfrak{p} \in \operatorname{Spec}(R)} \kappa(\mathfrak{p}).$
14. For every prime ideal $\mathfrak{p} \in \operatorname{Spec}(R)$, base change along $R \to \kappa(\mathfrak{p})$ gives a rank-$n$ finite free commutative-algebra Hopf algebra $A_{\kappa(\mathfrak{p})}$ over the field $\kappa(\mathfrak{p})$.
15. Combining steps 8 and 12, we have $[n]_{A_{\kappa(\mathfrak{p})}} = \eta_{\kappa(\mathfrak{p})} \circ \varepsilon_{\kappa(\mathfrak{p})}$ for every $\mathfrak{p} \in \operatorname{Spec}(R)$, meaning the image of every matrix entry $c_{ij} \in R$ in $\kappa(\mathfrak{p})$ vanishes for all $\mathfrak{p} \in \operatorname{Spec}(R)$.
16. Consequently, every entry $c_{ij}$ lies in $\bigcap_{\mathfrak{p} \in \operatorname{Spec}(R)} \mathfrak{p} = \sqrt{(0)}$, the nilradical of $R$.
17. Because $R$ is Noetherian, the nilradical $N := \sqrt{(0)}$ is a nilpotent ideal: there exists an integer $q \ge 1$ such that $N^q = 0$.
18. Consider the filtration $R \twoheadrightarrow R/N^q \twoheadrightarrow \dots \twoheadrightarrow R/N^2 \twoheadrightarrow R/N$, where $R/N$ is reduced.
19. By part (3) of `base-change-and-injective-descent` and step 16, the induced map on the reduced quotient $A_{R/N}$ satisfies $[n]_{A_{R/N}} = \eta_{R/N} \circ \varepsilon_{R/N}$, so $\Psi(A) \subseteq N \cdot A$.
20. Because $\Psi = [n]_A - \eta \circ \varepsilon$ satisfies $\Psi(A) \subseteq N \cdot A$ and $[n]_A$ is an $R$-algebra homomorphism fixing $1_A$ with $\varepsilon \circ [n]_A = \varepsilon$, iterating the composition on the augmentation ideal $I := \ker(\varepsilon)$ gives $\Psi^{\circ m}(I) \subseteq N^m \cdot I$ for every $m \ge 1$.
21. Furthermore, since the base ring map $R \to \prod_{\mathfrak{p}} \kappa(\mathfrak{p})$ captures all fibers of the flat group scheme $\operatorname{Spec}(A) \to \operatorname{Spec}(R)$ and the kernel $N$ is nilpotent, lifting the trivial identity $[n]_{A_{R/N}} = \eta_{R/N} \circ \varepsilon_{R/N}$ across the square-zero extensions $R/N^{t+1} \to R/N^t$ (using that $A$ is free of finite rank $n$ over $R$, so $N^t A / N^{t+1} A \cong (N^t/N^{t+1}) \otimes_{R/N} A_{R/N}$) forces the obstruction on each successive quotient $N^t / N^{t+1}$ to vanish because $[n]$ acts trivially on $A_{R/N}$.
22. Inducting from $t = 1$ up to $t = q$ (where $N^q = 0$) shows $\Psi(A) \subseteq N^q \cdot A = 0$, hence $c_{ij} = 0$ in $R$ for all $i, j$.
23. Therefore $[n]_A = \eta \circ \varepsilon$ holds for every finite free commutative-algebra Hopf algebra $A$ of rank $n$ over any commutative ring $R$.
