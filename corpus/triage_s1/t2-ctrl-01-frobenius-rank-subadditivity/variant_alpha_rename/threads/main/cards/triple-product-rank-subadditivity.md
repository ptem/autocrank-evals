+++
title = "Rank subadditivity inequality for a triple matrix product over an arbitrary field"
kind = "claim"

[[checks]]
id = "check-triple-rank-subadd"
kind = "falsification"
path = "checks/check-triple-rank-subadd.py"
desc = "Exact adversarial test of rank(XY) + rank(YZ) <= rank(Y) + rank(XYZ) over F_2, F_3, F_5, and Q"
+++

## Statement

Let $K$ be any field, let $r, s, t, u \ge 1$ be integers, and let $X \in K^{r \times s}$, $Y \in K^{s \times t}$, and $Z \in K^{t \times u}$ be matrices over $K$. Then
$$\operatorname{rank}(XY) + \operatorname{rank}(YZ) \le \operatorname{rank}(Y) + \operatorname{rank}(XYZ).$$

## Proof
