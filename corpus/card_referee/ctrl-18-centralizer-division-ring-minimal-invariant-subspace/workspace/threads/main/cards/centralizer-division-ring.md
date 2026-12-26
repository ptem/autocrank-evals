+++
title = "Division-ring structure of the centralizer of an irreducible operator family"
kind = "claim"
+++

## Statement

Let $K$ be a field, let $V$ be a nonzero $K$-vector space, and let $\mathcal{A} \subseteq \operatorname{End}_K(V)$ be a set of linear operators such that $\{0\}$ and $V$ are the only $K$-subspaces $W \subseteq V$ satisfying $T(W) \subseteq W$ for all $T \in \mathcal{A}$.
Define $D = \{L \in \operatorname{End}_K(V) : L T = T L \text{ for all } T \in \mathcal{A}\}$.
Then every nonzero operator $L \in D$ is invertible in $D$. Moreover, if $K$ is algebraically closed and $\dim_K V < \infty$, then $D = \{\lambda\,\mathrm{id}_V : \lambda \in K\}$.

## Proof

The set $D$ is a unital subring of $\operatorname{End}_K(V)$ containing $\mathrm{id}_V \neq 0$ (as $V \neq \{0\}$).
Let $L \in D$ be nonzero. For any $v \in \ker(L)$ and $T \in \mathcal{A}$, $L(T(v)) = T(L(v)) = 0$, so $T(\ker L) \subseteq \ker L$.
For any $w = L(u) \in \operatorname{im}(L)$ and $T \in \mathcal{A}$, $T(w) = T(L(u)) = L(T(u)) \in \operatorname{im}(L)$, so $T(\operatorname{im} L) \subseteq \operatorname{im} L$.
Because $L \neq 0$, we have $\ker(L) \neq V$ and $\operatorname{im}(L) \neq \{0\}$; since $\{0\}$ and $V$ are the only $\mathcal{A}$-invariant subspaces, $\ker(L) = \{0\}$ and $\operatorname{im}(L) = V$, so $L$ has a $K$-linear inverse $L^{-1} \in \operatorname{End}_K(V)$.
Multiplying $L T = T L$ on the left and right by $L^{-1}$ gives $T L^{-1} = L^{-1} T$ for all $T \in \mathcal{A}$, so $L^{-1} \in D$.
Now assume additionally that $K$ is algebraically closed and $1 \le \dim_K V < \infty$, and let $L \in D$. The characteristic polynomial of $L$ in $K[x]$ has degree $\dim_K V \ge 1$, so it has a root $\lambda \in K$.
Then $L - \lambda\,\mathrm{id}_V \in D$ has nonzero kernel (an eigenspace for $\lambda$), hence is not invertible in $D$. By the first part, $L - \lambda\,\mathrm{id}_V = 0$, so $L = \lambda\,\mathrm{id}_V$.
