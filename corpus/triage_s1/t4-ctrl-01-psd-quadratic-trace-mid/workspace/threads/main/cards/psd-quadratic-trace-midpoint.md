+++
title = "Joint convexity of the Euclidean matrix-square-root trace functional on PSD pairs"
kind = "claim"

[[checks]]
id = "check-psd-quad-trace-mid"
kind = "falsification"
path = "checks/check-psd-quad-trace-mid.py"
+++

## Statement

For every integer $n \ge 1$ and all $n \times n$ complex self-adjoint positive semidefinite matrices $A_1, A_2, B_1, B_2 \in \mathbb{C}^{n \times n}$ (meaning $M^* = M$ and $x^* M x \ge 0$ for all $x \in \mathbb{C}^n$), letting $X^{1/2}$ denote the unique positive semidefinite square root of a positive semidefinite matrix $X$,
$$\operatorname{tr}\!\left(\left(\left(\frac{A_1 + A_2}{2}\right)^2 + \left(\frac{B_1 + B_2}{2}\right)^2\right)^{1/2}\right) \le \frac{1}{2}\operatorname{tr}\!\left((A_1^2 + B_1^2)^{1/2}\right) + \frac{1}{2}\operatorname{tr}\!\left((A_2^2 + B_2^2)^{1/2}\right).$$

## Proof
