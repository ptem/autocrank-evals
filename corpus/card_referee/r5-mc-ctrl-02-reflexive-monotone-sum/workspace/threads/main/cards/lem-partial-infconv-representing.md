+++
title = "Partial infimal convolution representing function for sums in arbitrary Banach spaces"
kind = "claim"
deps = ["def-monotone-representing-duality", "lem-representing-func-existence", "lem-fenchel-domain-qualification"]
+++

## Statement

In ANY real Banach space $X$, if $A, B : X \rightrightarrows X^*$ are maximally monotone with $\operatorname{dom}(A) \cap \operatorname{int}(\operatorname{dom}(B)) \neq \emptyset$, then $h(x, x^*) := \inf_{u^* + v^* = x^*} (F_A(x, u^*) + F_B(x, v^*))$ is proper and convex on $X \times X^*$, satisfies $h(x, x^*) \ge \langle x, x^* \rangle$ with equality on $\operatorname{gr}(A + B)$, and has $h^*(y^*, y^{**}) = \min_{u^* + v^* = y^*} (F_A^*(u^*, y^{**}) + F_B^*(v^*, y^{**}))$ for all $(y^*, y^{**}) \in X^* \times X^{**}$.
