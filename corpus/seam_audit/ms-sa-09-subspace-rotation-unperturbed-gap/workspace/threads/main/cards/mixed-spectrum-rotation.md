+++
title = "Mixed-Spectrum Subspace Rotation Estimate"
kind = "claim"
deps = []
+++

## Statement
If the mixed spectral separation $\delta_{\mathrm{mix}} := \min_{1 \le j \le r < k \le n} |\tilde{\lambda}_k - \lambda_j|$ is strictly positive, then $s(V, \tilde{V}) \le \frac{\|E V\|_E}{\delta_{\mathrm{mix}}}$.

## Proof
Using $\tilde{A} = A + E$, $\tilde{V}_\perp^T \tilde{A} = \tilde{\Lambda}_2 \tilde{V}_\perp^T$, and $A V = V \Lambda_1$, we compute the residual identity
\[
\tilde{V}_\perp^T E V = \tilde{V}_\perp^T (\tilde{A} - A) V = \tilde{\Lambda}_2 (\tilde{V}_\perp^T V) - (\tilde{V}_\perp^T V) \Lambda_1.
\]
The $(k - r, j)$-entry of the right-hand side ($1 \le j \le r < k \le n$) equals $(\tilde{\lambda}_k - \lambda_j) (\tilde{V}_\perp^T V)_{k-r, j}$. Taking squared entrywise norms gives
\[
\|\tilde{V}_\perp^T E V\|_E^2 = \sum_{k=r+1}^n \sum_{j=1}^r (\tilde{\lambda}_k - \lambda_j)^2 (\tilde{V}_\perp^T V)_{k-r, j}^2 \ge \delta_{\mathrm{mix}}^2 \|\tilde{V}_\perp^T V\|_E^2 = \delta_{\mathrm{mix}}^2\, s(V, \tilde{V})^2.
\]
Because $\tilde{V}_\perp$ has orthonormal columns, $\|\tilde{V}_\perp^T E V\|_E \le \|E V\|_E$, and dividing by $\delta_{\mathrm{mix}} > 0$ yields $s(V, \tilde{V}) \le \|E V\|_E / \delta_{\mathrm{mix}}$.
