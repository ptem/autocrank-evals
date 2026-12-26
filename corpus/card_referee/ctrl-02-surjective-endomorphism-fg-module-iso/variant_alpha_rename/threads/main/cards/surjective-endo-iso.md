+++
title = "Surjective endomorphisms of finitely generated modules are isomorphisms"
kind = "claim"
+++

## Statement

Let $A$ be a commutative ring with unity, let $N$ be a finitely generated $A$-module, and let $\psi : N \to N$ be a surjective $A$-module homomorphism.
Then $\psi$ is an $A$-module isomorphism.

## Proof

If $N = \{0\}$, then $\psi$ is the unique bijection $\{0\} \to \{0\}$.
Assume $N$ is generated over $A$ by $e_1, \dots, e_d \in N$ ($d \ge 1$). Equip $N$ with an $A[s]$-module structure via $f(s) \cdot x = f(\psi)(x)$ for $f \in A[s]$ and $x \in N$; this is well-defined because $A$ is commutative and $\psi$ is $A$-linear.
Because $\psi$ is surjective, for each $i \in \{1, \dots, d\}$ choose $u_i \in N$ with $\psi(u_i) = e_i$, and write $u_i = \sum_{j=1}^d c_{ij} e_j$ with $c_{ij} \in A$, so $e_i = \psi(u_i) = \sum_{j=1}^d (s c_{ij}) \cdot e_j$.
Let $C = (c_{ij}) \in M_d(A)$ and $D = I_d - s C \in M_d(A[s])$. In $N^d$, the column vector $\mathbf{e} = (e_1, \dots, e_d)^T$ satisfies $D \mathbf{e} = \mathbf{0}$.
Over the commutative ring $A[s]$, the classical adjugate satisfies $\operatorname{adj}(D) D = \det(D) I_d$. Left-multiplying $D \mathbf{e} = \mathbf{0}$ by $\operatorname{adj}(D)$ yields $\det(D) \cdot e_i = 0$ for every $i = 1, \dots, d$.
Since $e_1, \dots, e_d$ generate $N$ over $A$ and multiplication by $\det(D)$ is $A$-linear, $\det(D) \cdot x = 0$ for all $x \in N$.
Evaluating $\det(I_d - s C)$ at $s = 0$ gives $1$, so $\det(D) = 1 - s g(s)$ for some $g(s) \in A[s]$.
For every $x \in N$, $0 = (1 - s g(s)) \cdot x = x - g(\psi)(\psi(x))$, so $\psi(x) = 0$ implies $x = 0$. Hence $\psi$ is injective and therefore an isomorphism.
