+++
title = "Symmetric maximizer property for Frobenius operator norms of linear matrix equations"
kind = "claim"

[[checks]]
id = "check-matrix-eq-sym-norm"
kind = "falsification"
path = "checks/check-matrix-eq-sym-norm.py"
+++

## Statement

For an integer $n \ge 2$ and a real matrix $A \in \mathbb{R}^{n \times n}$, define the linear operator $\mathcal{L}_A : \mathbb{R}^{n \times n} \to \mathbb{R}^{n \times n}$ by $\mathcal{L}_A(X) := A X + X A^{\top}$, and equip $\mathbb{R}^{n \times n}$ with the Frobenius norm $\|X\|_F := (\operatorname{tr}(X^{\top} X))^{1/2}$. Because $\mathcal{L}_A$ preserves both the symmetric subspace $\mathcal{S}_n := \{X : X^{\top} = X\}$ and the skew-symmetric subspace $\mathcal{K}_n := \{X : X^{\top} = -X\}$ (which are Frobenius-orthogonal), $\|\mathcal{L}_A\|_{F \to F} = \max(\|\mathcal{L}_A|_{\mathcal{S}_n}\|_{F \to F},\, \|\mathcal{L}_A|_{\mathcal{K}_n}\|_{F \to F})$. Then for every $n \ge 2$ and every $A \in \mathbb{R}^{n \times n}$, the symmetric subspace always dominates:
$$\max_{X \in \mathcal{K}_n,\, \|X\|_F = 1} \|A X + X A^{\top}\|_F \le \max_{X \in \mathcal{S}_n,\, \|X\|_F = 1} \|A X + X A^{\top}\|_F.$$

## Proof
