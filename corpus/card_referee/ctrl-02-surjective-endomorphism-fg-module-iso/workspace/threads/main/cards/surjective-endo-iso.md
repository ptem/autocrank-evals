+++
title = "Surjective endomorphisms of finitely generated modules are isomorphisms"
kind = "claim"
+++

## Statement

Let $R$ be a commutative ring with unity, let $M$ be a finitely generated $R$-module, and let $\varphi : M \to M$ be a surjective $R$-module homomorphism.
Then $\varphi$ is an $R$-module isomorphism.

## Proof

If $M = \{0\}$, then $\varphi$ is the unique bijection $\{0\} \to \{0\}$.
Assume $M$ is generated over $R$ by $m_1, \dots, m_n \in M$ ($n \ge 1$). Equip $M$ with an $R[t]$-module structure via $p(t) \cdot m = p(\varphi)(m)$ for $p \in R[t]$ and $m \in M$; this is well-defined because $R$ is commutative and $\varphi$ is $R$-linear.
Because $\varphi$ is surjective, for each $i \in \{1, \dots, n\}$ choose $w_i \in M$ with $\varphi(w_i) = m_i$, and write $w_i = \sum_{j=1}^n a_{ij} m_j$ with $a_{ij} \in R$, so $m_i = \varphi(w_i) = \sum_{j=1}^n (t a_{ij}) \cdot m_j$.
Let $A = (a_{ij}) \in M_n(R)$ and $B = I_n - t A \in M_n(R[t])$. In $M^n$, the column vector $\mathbf{m} = (m_1, \dots, m_n)^T$ satisfies $B \mathbf{m} = \mathbf{0}$.
Over the commutative ring $R[t]$, the classical adjugate satisfies $\operatorname{adj}(B) B = \det(B) I_n$. Left-multiplying $B \mathbf{m} = \mathbf{0}$ by $\operatorname{adj}(B)$ yields $\det(B) \cdot m_i = 0$ for every $i = 1, \dots, n$.
Since $m_1, \dots, m_n$ generate $M$ over $R$ and multiplication by $\det(B)$ is $R$-linear, $\det(B) \cdot m = 0$ for all $m \in M$.
Evaluating $\det(I_n - t A)$ at $t = 0$ gives $1$, so $\det(B) = 1 - t q(t)$ for some $q(t) \in R[t]$.
For every $m \in M$, $0 = (1 - t q(t)) \cdot m = m - q(\varphi)(\varphi(m))$, so $\varphi(m) = 0$ implies $m = 0$. Hence $\varphi$ is injective and therefore an isomorphism.
