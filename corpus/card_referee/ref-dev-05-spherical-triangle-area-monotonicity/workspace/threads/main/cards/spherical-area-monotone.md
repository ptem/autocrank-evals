+++
title = "Strict monotonicity of spherical triangle area in each side length"
kind = "claim"

[[checks]]
id = "check-spherical-area"
kind = "falsification"
path = "checks/check-spherical-area.py"
description = "Check spherical triangle area monotonicity as side c increases with a, b fixed"
+++

## Statement

Let $a, b, c \in (0, \pi)$ be the side lengths of a non-degenerate spherical triangle on the unit sphere $S^2$ (satisfying $a + b + c < 2\pi$ and strict triangle inequalities $|a - b| < c < a + b$).
Then the spherical area $\operatorname{Area}(a, b, c)$ is a strictly increasing function of $c$ whenever $a$ and $b$ are held fixed.

## Proof

Let $A, B, C \in (0, \pi)$ be the interior angles opposite sides $a, b, c$, respectively.
By the spherical law of cosines, $\cos C = \frac{\cos c - \cos a \cos b}{\sin a \sin b}$.
With $a, b \in (0, \pi)$ fixed, $\sin a \sin b > 0$ and $\cos c$ is strictly decreasing on $(0, \pi)$, so $\cos C$ is strictly decreasing in $c$.
Hence the opposite angle $C$ is a strictly increasing function of $c$.
By Girard's theorem, $\operatorname{Area}(a, b, c) = A + B + C - \pi$; since increasing $c$ strictly opens the opposite angle $C$, the total spherical excess $A + B + C - \pi$ strictly increases with $c$.
