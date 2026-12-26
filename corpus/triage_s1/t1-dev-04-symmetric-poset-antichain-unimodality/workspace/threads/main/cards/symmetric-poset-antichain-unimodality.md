+++
title = "Unimodality of antichain polynomials for connected strongly Sperner symmetric posets"
kind = "claim"
deps = ["ranked-sperner-poset"]
+++

## Statement

Let $P$ be a finite connected ranked poset that is rank-symmetric, rank-unimodal, and strongly Sperner (as defined in `ranked-sperner-poset`). Let $a_k(P)$ denote the number of antichains of cardinality $k$ in $P$ ($a_0(P) = 1$). Then the sequence $(a_0(P), a_1(P), \dots, a_m(P))$ is unimodal: there exists $j$ such that $a_0(P) \le \dots \le a_j(P) \ge \dots \ge a_m(P)$.

## Proof
