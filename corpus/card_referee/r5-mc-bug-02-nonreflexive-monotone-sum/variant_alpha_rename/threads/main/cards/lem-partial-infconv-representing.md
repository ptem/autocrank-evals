+++
title = "Partial infimal convolution representing function for sums in arbitrary Banach spaces"
kind = "claim"
deps = ["def-monotone-representing-duality", "lem-representing-func-existence", "lem-fenchel-domain-qualification"]
+++

## Statement

In ANY real Banach space $E$, if $M, N : E \rightrightarrows E^*$ are maximally monotone with $\operatorname{dom}(M) \cap \operatorname{int}(\operatorname{dom}(N)) \neq \emptyset$, then $\psi(x, x^*) := \inf_{u^* + v^* = x^*} (\Phi_M(x, u^*) + \Phi_N(x, v^*))$ is proper and convex on $E \times E^*$, satisfies $\psi(x, x^*) \ge \langle x, x^* \rangle$ with equality on $\operatorname{gr}(M + N)$, and has $\psi^*(y^*, y^{**}) = \min_{u^* + v^* = y^*} (\Phi_M^*(u^*, y^{**}) + \Phi_N^*(v^*, y^{**}))$ for all $(y^*, y^{**}) \in E^* \times E^{**}$.
