+++
title = "Perturbation Norm and Eigenvalue Stability"
kind = "claim"
deps = []
+++

## Statement
(a) $\|E V\|_E \le \min(\sqrt{r}\,\|E\|_2, \|E\|_E)$. (b) For every $1 \le k \le n$, $|\tilde{\lambda}_k - \lambda_k| \le \|E\|_2$.

## Proof
(a) If $v_1, \dots, v_r$ are the orthonormal columns of $V$, then $\|EV\|_E^2 = \sum_{j=1}^r \|E v_j\|_2^2 \le r\,\|E\|_2^2$, and since $V$ extends to an orthogonal matrix $[V\; V_\perp]$, $\|EV\|_E^2 \le \|EV\|_E^2 + \|EV_\perp\|_E^2 = \|E\|_E^2$. (b) By the min-max variational characterization of symmetric eigenvalues, $\tilde{\lambda}_k = \max_{\dim U = k} \min_{x \in U, \|x\|_2 = 1} x^T(A + E)x \le \max_{\dim U = k} \min_{x \in U, \|x\|_2 = 1} (x^T A x + \|E\|_2) = \lambda_k + \|E\|_2$; reversing the roles of $A$ and $\tilde{A}$ gives $|\tilde{\lambda}_k - \lambda_k| \le \|E\|_2$.
