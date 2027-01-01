+++
title = "Rank subadditivity inequality for a triple matrix product over an arbitrary field"
kind = "claim"

[[checks]]
id = "check-triple-rank-subadd"
kind = "falsification"
path = "checks/check-triple-rank-subadd.py"
desc = "Exact adversarial test of rank(AB) + rank(BC) <= rank(B) + rank(ABC) over F_2, F_3, F_5, and Q"
+++

## Statement

Let $\mathbb{F}$ be any field, let $m, n, p, q \ge 1$ be integers, and let $A \in \mathbb{F}^{m \times n}$, $B \in \mathbb{F}^{n \times p}$, and $C \in \mathbb{F}^{p \times q}$ be matrices over $\mathbb{F}$. Then
$$\operatorname{rank}(AB) + \operatorname{rank}(BC) \le \operatorname{rank}(B) + \operatorname{rank}(ABC).$$

## Proof
