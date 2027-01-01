+++
title = "Unconditional Orthogonal Alignment Under Unperturbed Separation"
kind = "claim"
deps = ["main/matrix-norm-eig-stability", "main/mixed-spectrum-rotation"]
+++

## Statement
Suppose the unperturbed spectral separation $\gamma := \lambda_r - \lambda_{r+1}$ is strictly positive. Then there exists an orthogonal matrix $Q \in O(r)$ such that
\[
\|\tilde{V} Q - V\|_E \le \frac{2\sqrt{2}\, \sqrt{r}\, \|E\|_2}{\gamma}.
\]

## Proof
First establish $\min_{Q \in O(r)} \|\tilde{V} Q - V\|_E \le \sqrt{2}\, s(V, \tilde{V})$. Take a singular value decomposition $\tilde{V}^T V = W_1 \Sigma W_2^T$ with $W_1, W_2 \in O(r)$ and singular values $\sigma_1, \dots, \sigma_r \in [0, 1]$ (since $\|\tilde{V}^T V\|_2 \le 1$), and put $Q := W_1 W_2^T \in O(r)$. Then $\operatorname{tr}(Q^T \tilde{V}^T V) = \sum_{i=1}^r \sigma_i$, and since $1 - \sigma_i \le 1 - \sigma_i^2$ on $[0, 1]$,
\[
\|\tilde{V} Q - V\|_E^2 = 2 \sum_{i=1}^r (1 - \sigma_i) \le 2 \sum_{i=1}^r (1 - \sigma_i^2) = 2\bigl(r - \|\tilde{V}^T V\|_E^2\bigr) = 2\, s(V, \tilde{V})^2.
\]
It remains to prove $s(V, \tilde{V}) \le \frac{2 \sqrt{r}\, \|E\|_2}{\gamma}$ unconditionally by considering two cases.
Case 1 ($\|E\|_2 < \gamma / 2$): For every $1 \le j \le r < k \le n$, Lemma~\ref{lemma:matrix-norm-eig-stability}(b) yields $\tilde{\lambda}_k \le \lambda_k + \|E\|_2 \le \lambda_{r+1} + \|E\|_2$, and therefore
\[
\lambda_j - \tilde{\lambda}_k \ge \lambda_r - \lambda_{r+1} - \|E\|_2 = \gamma - \|E\|_2 > \frac{\gamma}{2} > 0.
\]
Thus $\delta_{\mathrm{mix}} = \min_{1 \le j \le r < k \le n} |\tilde{\lambda}_k - \lambda_j| > \gamma / 2 > 0$. Applying Theorem~\ref{theorem:mixed-spectrum-rotation} and Lemma~\ref{lemma:matrix-norm-eig-stability}(a) yields $s(V, \tilde{V}) \le \|EV\|_E / \delta_{\mathrm{mix}} \le \frac{2 \sqrt{r}\, \|E\|_2}{\gamma}$.
Case 2 ($\|E\|_2 \ge \gamma / 2$): By the Section~1 identity $s(V, \tilde{V})^2 = r - \|\tilde{V}^T V\|_E^2 \le r$, we have directly $s(V, \tilde{V}) \le \sqrt{r} \le \frac{2 \sqrt{r}\, \|E\|_2}{\gamma}$.
In both cases $\|\tilde{V} Q - V\|_E \le \sqrt{2}\, s(V, \tilde{V}) \le \frac{2\sqrt{2}\, \sqrt{r}\, \|E\|_2}{\gamma}$.
