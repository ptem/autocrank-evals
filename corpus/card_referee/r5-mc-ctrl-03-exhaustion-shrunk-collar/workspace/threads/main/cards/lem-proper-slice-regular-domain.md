+++
title = "Proper collar sub-strips induce regular domains and proper embeddings into Int(M)"
kind = "claim"
deps = ["def-regular-domain-collar", "lem-smooth-cutoff-isotopy"]
+++

## Statement

Suppose a collar embedding $E : [0, 1) \times \partial M \to M$ satisfies that for some $0 < a < b < 1$, $E|_{[0, b] \times \partial M} : [0, b] \times \partial M \to M$ is **proper** (equivalently $E([0, b] \times \partial M)$ is closed in $M$). Then $M_0 := M \setminus E([0, a) \times \partial M)$ is a regular domain in $\operatorname{Int} M$, and the push-in map $R : M \to \operatorname{Int} M$ defined via $\beta_1$ on $E([0, 1) \times \partial M)$ and $\mathrm{id}$ outside $E([0, b] \times \partial M)$ is a proper smooth embedding onto $M_0$.
