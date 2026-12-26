+++
title = "Sharp factor-two Frobenius bound on matrix commutators"
kind = "claim"

[[checks]]
id = "check-commutator-l2"
kind = "falsification"
path = "checks/check-commutator-l2.py"
+++

## Statement

For every integer $n \ge 1$ and all matrices $X, Y \in \mathbb{C}^{n \times n}$, define the entrywise $\ell_2$ norm $\|M\|_2 := (\operatorname{tr}(M^* M))^{1/2} = \left(\sum_{i,j=1}^n |m_{ij}|^2\right)^{1/2}$. Then
$$\|X Y - Y X\|_2^2 \le 2\, \|X\|_2^2\, \|Y\|_2^2.$$

## Proof
