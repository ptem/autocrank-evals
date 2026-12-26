+++
title = "Strict monotonicity of the q-permanent on non-diagonal real positive definite matrices"
kind = "claim"
deps = ["q-permanent-def"]

[[checks]]
id = "check-q-permanent-mono"
kind = "falsification"
path = "checks/check-q-permanent-mono.py"
+++

## Statement

Let $n \ge 2$ be an integer and let $A \in \mathbb{R}^{n \times n}$ be a non-diagonal real symmetric positive definite matrix. Using $P_q(A)$ from `q-permanent-def`, the function $q \mapsto P_q(A)$ is strictly increasing on $[0, \infty)$; that is, $P_{q_2}(A) > P_{q_1}(A)$ whenever $q_2 > q_1 \ge 0$.

## Proof
