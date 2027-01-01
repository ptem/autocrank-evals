+++
title = "Iterated Subadditivity"
kind = "claim"
deps = []
+++

## Statement
If $(a_n)_{n \ge 1}$ is a real sequence satisfying $a_{u+v} \le a_u + a_v$ for all $u, v \ge 1$, then $a_{qm + r} \le q\,a_m + a_r$ for all integers $q \ge 1$, $m \ge 1$, and $r \ge 1$.

## Proof
First $a_{qm} \le q\,a_m$ by induction on $q \ge 1$, and one further application of subadditivity gives $a_{qm+r} \le a_{qm} + a_r \le q\,a_m + a_r$.
