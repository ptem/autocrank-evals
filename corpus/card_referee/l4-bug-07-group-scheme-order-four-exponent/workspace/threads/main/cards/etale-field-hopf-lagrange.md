+++
title = "Order annihilation for split etale finite Hopf algebras over a field"
kind = "lemma"
deps = ["finite-free-hopf-algebra-def"]
+++

## Statement

Let $K$ be a field and let $A$ be a finite free commutative-algebra Hopf algebra of rank $n \ge 1$ over $K$. Suppose that $A \otimes_K \overline{K}$ is isomorphic as a $\overline{K}$-algebra to the finite product $\overline{K}^n$ (where $\overline{K}$ is an algebraic closure of $K$; in particular, this holds automatically whenever $\operatorname{char}(K) = 0$). Then $[n]_A = \eta \circ \varepsilon$.

## Proof

1. Set $\bar{A} := A \otimes_K \overline{K}$, which is a finite free commutative-algebra Hopf algebra of rank $n$ over $\overline{K}$ whose $n$-th convolution power is $[n]_{\bar{A}} = [n]_A \otimes_K \mathrm{id}_{\overline{K}}$.
2. Because $K \hookrightarrow \overline{K}$ is injective and $A$ is a free $K$-module, the canonical map $A \to \bar{A}$ is injective, so $[n]_{\bar{A}} = \eta_{\bar{A}} \circ \varepsilon_{\bar{A}}$ implies $[n]_A = \eta \circ \varepsilon$.
3. By hypothesis, $\bar{A} \cong \overline{K}^n$ as a $\overline{K}$-algebra, so there are exactly $n$ distinct $\overline{K}$-algebra homomorphisms $\phi_1, \dots, \phi_n : \bar{A} \to \overline{K}$ (the $n$ coordinate projections), and the evaluation map $\mathrm{ev} : \bar{A} \to \prod_{j=1}^n \overline{K}$ sending $a \mapsto (\phi_1(a), \dots, \phi_n(a))$ is a $\overline{K}$-algebra isomorphism.
4. Thus the group $G(\overline{K}) = \operatorname{Hom}_{\overline{K}\text{-alg}}(\bar{A}, \overline{K}) = \{\phi_1, \dots, \phi_n\}$ is a finite group of order $n$.
5. By Lagrange's theorem in the finite group $G(\overline{K})$, every element $\phi_j \in G(\overline{K})$ satisfies $\phi_j^n = 1_{G(\overline{K})} = \varepsilon_{\bar{A}}$ (viewing $\varepsilon_{\bar{A}} : \bar{A} \to \overline{K}$ as the identity of $G(\overline{K})$).
6. On the other hand, by `finite-free-hopf-algebra-def`, $\phi_j^n = \phi_j \circ [n]_{\bar{A}}$ for each $j = 1, \dots, n$, and $\phi_j \circ (\eta_{\bar{A}} \circ \varepsilon_{\bar{A}}) = \varepsilon_{\bar{A}}$ since $\phi_j \circ \eta_{\bar{A}} = \mathrm{id}_{\overline{K}}$.
7. Therefore $\phi_j([n]_{\bar{A}}(a)) = \phi_j((\eta_{\bar{A}} \circ \varepsilon_{\bar{A}})(a))$ for every $a \in \bar{A}$ and every $j = 1, \dots, n$.
8. Because $\mathrm{ev} = (\phi_1, \dots, \phi_n)$ is injective, we conclude $[n]_{\bar{A}}(a) = (\eta_{\bar{A}} \circ \varepsilon_{\bar{A}})(a)$ for all $a \in \bar{A}$, whence $[n]_A = \eta \circ \varepsilon$.
