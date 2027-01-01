+++
title = "Strong commutativity of self-adjoint operators commuting on a common invariant core"
kind = "claim"
sources = ["ref-fa#resolvent-commute"]
+++

## Statement

Let $A$ and $B$ be self-adjoint (possibly unbounded) operators on a complex Hilbert space $\mathcal{H}$. Suppose there exists a dense subspace $\mathcal{D} \subseteq D(A) \cap D(B)$ such that $\mathcal{D}$ is a core for both $A$ and $B$, $A(\mathcal{D}) \subseteq \mathcal{D}$, $B(\mathcal{D}) \subseteq \mathcal{D}$, and $A B \psi = B A \psi$ for every $\psi \in \mathcal{D}$. Then the unitary groups commute: $e^{i t A} e^{i s B} = e^{i s B} e^{i t A}$ for all $s, t \in \mathbb{R}$.

## Proof

1. By Lemma 1.0 of `ref-fa#resolvent-commute`, to prove that $e^{i t A} e^{i s B} = e^{i s B} e^{i t A}$ for all $s, t \in \mathbb{R}$, it suffices to show that the bounded resolvents $R_A := (A + i I)^{-1}$ and $R_B := (B + i I)^{-1}$ satisfy $R_A R_B = R_B R_A$ on $\mathcal{H}$.
2. Because $\mathcal{D}$ is invariant under both $A$ and $B$ and $A B \psi = B A \psi$ for every $\psi \in \mathcal{D}$, we also have $(A + i I)(B + i I) \psi = (B + i I)(A + i I) \psi$ for all $\psi \in \mathcal{D}$.
3. Since $\mathcal{D}$ is a core for $A$ and for $B$, the images $(A + i I)\mathcal{D}$ and $(B + i I)\mathcal{D}$ are dense in $\mathcal{H}$, and the resolvent operators $R_A$ and $R_B$ are bounded with norm at most $1$.
4. Multiplying the identity $(A + i I)(B + i I) \psi = (B + i I)(A + i I) \psi$ on the left by $R_A R_B$ and evaluating at $\psi = R_B R_A \varphi$ for $\varphi$ in the dense subspace $(A + i I)(B + i I)\mathcal{D}$ yields $R_A R_B \varphi = R_B R_A \varphi$ for all $\varphi$ in a dense subspace of $\mathcal{H}$.
5. Because $R_A R_B$ and $R_B R_A$ are bounded linear operators agreeing on a dense subspace, they coincide everywhere on $\mathcal{H}$, so $e^{i t A}$ and $e^{i s B}$ commute by Lemma 1.0.
