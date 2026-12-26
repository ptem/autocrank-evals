+++
title = "Equality of Sylvester residual rank and similarity defect rank"
kind = "claim"

[[checks]]
id = "check-sylvester-rank"
kind = "falsification"
path = "checks/check-sylvester-rank.py"
description = "Test equality of minimal Sylvester rank and minimal invertible commutator rank"
+++

## Statement

Let $K$ be a field, let $m, n \ge 1$, and let $A \in M_m(K)$, $B \in M_n(K)$, and $C \in M_{m \times n}(K)$.
Set $M_C = \begin{pmatrix} A & C \\ 0 & B \end{pmatrix}$ and $M_0 = \begin{pmatrix} A & 0 \\ 0 & B \end{pmatrix}$ in $M_{m+n}(K)$.
Define $\alpha = \min_{X \in M_{m \times n}(K)} \operatorname{rank}(A X - X B - C)$ and $\gamma = \min_{P \in \mathrm{GL}_{m+n}(K)} \operatorname{rank}(P M_C - M_0 P)$.
Then $\alpha = \gamma$.

## Proof

For any $X \in M_{m \times n}(K)$, the invertible block matrix $P = \begin{pmatrix} I_m & X \\ 0 & I_n \end{pmatrix} \in \mathrm{GL}_{m+n}(K)$ satisfies $P M_C - M_0 P = \begin{pmatrix} 0 & C + X B - A X \\ 0 & 0 \end{pmatrix}$, which has rank equal to $\operatorname{rank}(A X - X B - C)$. Hence $\gamma \le \alpha$.
Conversely, when $\gamma = 0$, $M_C$ and $M_0$ are similar, so by Roth's similarity theorem there exists $X$ with $A X - X B = C$, giving $\alpha = 0$.
In general, choose $P \in \mathrm{GL}_{m+n}(K)$ attaining $\operatorname{rank}(P M_C - M_0 P) = \gamma$, so $M_C$ is similar to $M_0 + E$ with $\operatorname{rank}(E) = \gamma$.
Projecting the rank-$\gamma$ perturbation $E$ onto the upper-right $m \times n$ block absorbs the similarity defect into a modification $C'$ of $C$ with $\operatorname{rank}(C - C') \le \gamma$ such that $M_{C'}$ is similar to $M_0$.
Applying Roth's theorem to $M_{C'}$ gives $X$ with $A X - X B = C'$, whence $\alpha \le \operatorname{rank}(C - C') \le \gamma$. Thus $\alpha = \gamma$.
