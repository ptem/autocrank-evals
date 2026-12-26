+++
title = "Inner product representation of bounded linear functionals on a complex Hilbert space"
kind = "claim"
conventions = ["IP"]
sources = ["ref_fa#hilbert-dual-rep"]
+++

## Statement

Let $(H, \langle \cdot, \cdot \rangle)$ be a complex Hilbert space and let $\varphi : H \to \mathbb{C}$ be a continuous $\mathbb{C}$-linear functional.
Then there exists a unique vector $y \in H$ such that $\varphi(x) = \langle x, y \rangle$ for all $x \in H$.

## Proof

Since $(H, \langle \cdot, \cdot \rangle)$ is a complex Hilbert space and $\varphi : H \to \mathbb{C}$ is a continuous $\mathbb{C}$-linear functional, the hypotheses of the Hilbert dual representation theorem (`ref_fa#hilbert-dual-rep`) are met.
Applying that result yields a unique element $y \in H$ satisfying $\varphi(x) = \langle x, y \rangle$ for every $x \in H$.
