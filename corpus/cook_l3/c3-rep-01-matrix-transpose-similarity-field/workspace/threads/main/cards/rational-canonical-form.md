+++
title = "Block-diagonal companion decomposition over an arbitrary field"
kind = "claim"
+++

## Statement

Let $F$ be an arbitrary field, let $n \ge 1$, and let $A \in M_n(F)$. Then there exists an invertible matrix $Q \in GL_n(F)$ such that $Q^{-1} A Q = \operatorname{diag}(C_{p_1}, \dots, C_{p_r})$, where each $p_j(t) = t^{m_j} + \sum_{k=0}^{m_j - 1} a_{j, k} t^k \in F[t]$ is a monic polynomial of degree $m_j \ge 1$ ($\sum_{j=1}^r m_j = n$) and $C_{p_j} \in M_{m_j}(F)$ is its companion matrix (for $m_j = 1$, $C_{p_j} = (-a_{j, 0})$; for $m_j \ge 2$, $(C_{p_j})_{i+1, i} = 1$ for $1 \le i \le m_j - 1$, $(C_{p_j})_{i, m_j} = -a_{j, i-1}$ for $1 \le i \le m_j$, and all other entries are $0$).

## Proof

1. Endow $V := F^n$ with the finitely generated torsion $F[t]$-module structure defined by $f(t) \cdot v := f(A) v$ for $f \in F[t]$ and $v \in V$.
2. Because $F[t]$ is a principal ideal domain, the structure theorem for finitely generated torsion modules over a PID decomposes $V$ as a finite direct sum of cyclic $F[t]$-submodules $V \cong \bigoplus_{j=1}^r F[t]/(p_j(t))$, where each $p_j \in F[t]$ is monic of degree $m_j = \dim_F(F[t]/(p_j)) \ge 1$ and $\sum_{j=1}^r m_j = n$.
3. On each cyclic summand $F[t]/(p_j(t))$, the ordered $F$-basis $(1, \bar{t}, \bar{t}^2, \dots, \bar{t}^{m_j - 1})$ maps $\bar{t}^{i-1} \mapsto \bar{t}^i$ for $1 \le i \le m_j - 1$ and $\bar{t}^{m_j - 1} \mapsto \bar{t}^{m_j} = -\sum_{k=0}^{m_j - 1} a_{j, k} \bar{t}^k$, so multiplication by $t$ has matrix $C_{p_j}$.
4. Concatenating the images of these cyclic bases in $V = F^n$ yields a basis matrix $Q \in GL_n(F)$ satisfying $Q^{-1} A Q = \operatorname{diag}(C_{p_1}, \dots, C_{p_r})$.
