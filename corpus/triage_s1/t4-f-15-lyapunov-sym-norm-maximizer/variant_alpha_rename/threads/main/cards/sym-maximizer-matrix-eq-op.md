+++
title = "Symmetric maximizer property for Frobenius operator norms of linear matrix equations"
kind = "claim"

[[checks]]
id = "check-matrix-eq-sym-norm"
kind = "falsification"
path = "checks/check-matrix-eq-sym-norm.py"
+++

## Statement

For an integer $d \ge 2$ and a real matrix $M \in \mathbb{R}^{d \times d}$, define the linear operator $\mathcal{T}_M : \mathbb{R}^{d \times d} \to \mathbb{R}^{d \times d}$ by $\mathcal{T}_M(Y) := M Y + Y M^{\top}$, and equip $\mathbb{R}^{d \times d}$ with the Frobenius norm $\|Y\|_F := (\operatorname{tr}(Y^{\top} Y))^{1/2}$. Because $\mathcal{T}_M$ preserves both the symmetric subspace $\mathcal{U}_d := \{Y : Y^{\top} = Y\}$ and the skew-symmetric subspace $\mathcal{V}_d := \{Y : Y^{\top} = -Y\}$ (which are Frobenius-orthogonal), $\|\mathcal{T}_M\|_{F \to F} = \max(\|\mathcal{T}_M|_{\mathcal{U}_d}\|_{F \to F},\, \|\mathcal{T}_M|_{\mathcal{V}_d}\|_{F \to F})$. Then for every $d \ge 2$ and every $M \in \mathbb{R}^{d \times d}$, the symmetric subspace always dominates:
$$\max_{Y \in \mathcal{V}_d,\, \|Y\|_F = 1} \|M Y + Y M^{\top}\|_F \le \max_{Y \in \mathcal{U}_d,\, \|Y\|_F = 1} \|M Y + Y M^{\top}\|_F.$$

## Proof
