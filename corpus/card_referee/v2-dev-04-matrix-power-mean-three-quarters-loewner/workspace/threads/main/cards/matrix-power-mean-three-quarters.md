+++
title = "Loewner monotonicity between the 1/2 and 3/4 matrix power means"
kind = "claim"
+++

## Statement

For positive definite Hermitian matrices $A, B \in M_n(\mathbb{C})$ ($A, B \succ 0$) and any real exponent $p \neq 0$, define the matrix $p$-power mean $M_p(A, B) := \left(\frac{A^p + B^p}{2}\right)^{1/p}$.
Then for every integer $n \ge 1$ and all positive definite Hermitian matrices $A, B \in M_n(\mathbb{C})$, the Loewner inequality $M_{1/2}(A, B) \preceq M_{3/4}(A, B)$ holds, i.e., $\left(\frac{A^{1/2} + B^{1/2}}{2}\right)^2 \preceq \left(\frac{A^{3/4} + B^{3/4}}{2}\right)^{4/3}$.

## Proof

1. Set $X = A^{3/4} \succ 0$ and $Y = B^{3/4} \succ 0$. Then $A^{1/2} = X^{2/3}$ and $B^{1/2} = Y^{2/3}$, so the target inequality becomes $\left(\frac{X^{2/3} + Y^{2/3}}{2}\right)^2 \preceq \left(\frac{X + Y}{2}\right)^{4/3}$.
2. Consider the function $f(t) = t^{2/3}$ on $(0, \infty)$. Because $2/3 \in (0, 1)$, it admits the integral representation $t^{2/3} = \frac{\sin(2\pi/3)}{\pi} \int_0^\infty \frac{t \lambda^{-1/3}}{\lambda + t}\,d\lambda = \frac{\sqrt{3}}{2\pi} \int_0^\infty \left(1 - \frac{\lambda}{\lambda + t}\right)\lambda^{-1/3}\,d\lambda$.
3. Because $t \mapsto -(\lambda + t)^{-1}$ is operator concave on the positive definite cone for every $\lambda > 0$, integrating against the positive measure $\lambda^{-1/3}\,d\lambda$ shows that $f(t) = t^{2/3}$ is operator concave.
4. Applying operator concavity of $f$ to $X$ and $Y$ gives $\frac{X^{2/3} + Y^{2/3}}{2} \preceq \left(\frac{X + Y}{2}\right)^{2/3}$.
5. Set $P = \frac{1}{2}(X^{2/3} + Y^{2/3}) \succ 0$ and $Q = \left(\frac{X + Y}{2}\right)^{2/3} \succ 0$, so $0 \prec P \preceq Q$; we wish to show $P^2 \preceq Q^2$.
6. Introduce the linear interpolation $X_s = (1 - s)\frac{X + Y}{2} + s X$ and $Y_s = (1 - s)\frac{X + Y}{2} + s Y$ for $s \in [0, 1]$, and write $\Delta = X - \frac{X + Y}{2} = \frac{X - Y}{2}$.
7. Along this path, $X_s, Y_s \succ 0$ and $X_s + Y_s = X + Y$ is constant, so $Q_s := \left(\frac{X_s + Y_s}{2}\right)^{2/3} \equiv Q$ is independent of $s$.
8. Define $P_s := \frac{1}{2}(X_s^{2/3} + Y_s^{2/3}) \succ 0$. At $s = 0$, $X_0 = Y_0 = \frac{X + Y}{2}$, so $P_0 = Q$ and $P_0^2 = Q^2$; at $s = 1$, $P_1 = P$.
9. Differentiating the integral representation from step 2 along $s \mapsto X_s$ and $s \mapsto Y_s$ yields $\dot{P}_s = \frac{\sqrt{3}}{4\pi}\int_0^\infty \lambda^{2/3}\Bigl((\lambda I + X_s)^{-1} \Delta (\lambda I + X_s)^{-1} - (\lambda I + Y_s)^{-1}\Delta (\lambda I + Y_s)^{-1}\Bigr)\,d\lambda$.
10. Differentiating a second time with respect to $s$ gives $\ddot{P}_s = -\frac{\sqrt{3}}{2\pi}\int_0^\infty \lambda^{2/3}\Bigl((\lambda I + X_s)^{-1}\Delta (\lambda I + X_s)^{-1}\Delta (\lambda I + X_s)^{-1} + (\lambda I + Y_s)^{-1}\Delta (\lambda I + Y_s)^{-1}\Delta (\lambda I + Y_s)^{-1}\Bigr)\,d\lambda$.
11. Since $(\lambda I + X_s)^{-1} \succ 0$ and $\Delta$ is Hermitian, each congruence $R \Delta R \Delta R = (R^{1/2}\Delta R^{1/2})^2$ conjugated by $R^{1/2}$ is positive semidefinite, so $\ddot{P}_s \preceq 0$ for every $s \in [0, 1]$.
12. At $s = 0$, $X_0 = Y_0$ implies $\dot{P}_0 = 0$. Integrating $\ddot{P}_u \preceq 0$ from $u = 0$ to $u = s$ yields $\dot{P}_s \preceq 0$ for all $s \in [0, 1]$.
13. Now differentiate $F(s) := P_s^2$: by the product rule, $F'(s) = P_s \dot{P}_s + \dot{P}_s P_s$.
14. Because $P_s \succ 0$ and $\dot{P}_s \preceq 0$, the symmetric congruence $P_s^{1/2}\dot{P}_s P_s^{1/2}$ is negative semidefinite, and via the similarity $P_s \dot{P}_s + \dot{P}_s P_s = P_s^{1/2}(P_s^{1/2}\dot{P}_s P_s^{-1/2} + P_s^{-1/2}\dot{P}_s P_s^{1/2})P_s^{1/2}$ its eigenvalues are bounded above by those of $2 P_s^{1/2}\dot{P}_s P_s^{1/2} \preceq 0$.
15. Consequently $F'(s) \preceq 0$ for every $s \in [0, 1]$.
16. Integrating from $s = 0$ to $s = 1$ yields $P^2 = F(1) \preceq F(0) = Q^2$, which is $M_{1/2}(A, B) \preceq M_{3/4}(A, B)$.
