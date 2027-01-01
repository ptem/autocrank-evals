+++
title = "Quadratic Square-Root Obstruction"
kind = "claim"
deps = []
+++

## Statement
Let $E$ be a field and $a \in E^\times \setminus E^2$, and let $\alpha_1$ satisfy $\alpha_1^2 = a$. If either $\alpha_1 \in E(\alpha_1)^2$ or $-\alpha_1 \in E(\alpha_1)^2$, then $\operatorname{char}(E) \neq 2$ and $a \in -4 E^4$.

## Proof
Write $\pm \alpha_1 = (u + v \alpha_1)^2 = (u^2 + v^2 a) + 2 u v \alpha_1$ with $u, v \in E$. Since $1, \alpha_1$ are $E$-linearly independent, $u^2 + v^2 a = 0$ and $2uv = \pm 1$. The second equation forces $\operatorname{char}(E) \neq 2$ and $u = \pm 1/(2v)$, and substituting into the first gives $a = -u^2/v^2 = -1/(4 v^4) = -4 (1/(2v))^4 \in -4 E^4$.
