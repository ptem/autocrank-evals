+++
title = "Sharp factor-two Frobenius bound on matrix commutators"
kind = "claim"

[[checks]]
id = "check-commutator-l2"
kind = "falsification"
path = "checks/check-commutator-l2.py"
+++

## Statement

For every integer $d \ge 1$ and all matrices $P, Q \in \mathbb{C}^{d \times d}$, define the Hilbert-Schmidt norm $\|T\|_{\mathrm{HS}} := (\operatorname{tr}(T^* T))^{1/2} = \left(\sum_{a,b=1}^d |t_{ab}|^2\right)^{1/2}$. Then
$$\|P Q - Q P\|_{\mathrm{HS}}^2 \le 2\, \|P\|_{\mathrm{HS}}^2\, \|Q\|_{\mathrm{HS}}^2.$$

## Proof
