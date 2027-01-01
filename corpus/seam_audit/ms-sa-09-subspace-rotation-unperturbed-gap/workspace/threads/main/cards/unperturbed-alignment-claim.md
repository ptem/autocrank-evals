+++
title = "Orthogonal Alignment Under Unperturbed Spectral Separation"
kind = "claim"
deps = ["main/matrix-norm-eig-stability", "main/mixed-spectrum-rotation"]
+++

## Statement
Suppose the unperturbed spectral separation $\gamma := \lambda_r - \lambda_{r+1}$ is strictly positive. Then there exists an orthogonal matrix $Q \in O(r)$ such that
\[
\|\tilde{V} Q - V\|_E \le \frac{\sqrt{2}\, \min(\sqrt{r}\,\|E\|_2, \|E\|_E)}{\gamma}.
\]

## Proof
First relate orthogonal alignment to the subspace sine distance. Let $\tilde{V}^T V = W_1 \Sigma W_2^T$ be a singular value decomposition with $W_1, W_2 \in O(r)$ and diagonal entries $\sigma_1, \dots, \sigma_r \in [0, 1]$ (since $\|\tilde{V}^T V\|_2 \le 1$), and set $Q := W_1 W_2^T \in O(r)$. Then $\operatorname{tr}(Q^T \tilde{V}^T V) = \sum_{i=1}^r \sigma_i$, so
\[
\|\tilde{V} Q - V\|_E^2 = \|\tilde{V} Q\|_E^2 + \|V\|_E^2 - 2 \operatorname{tr}(Q^T \tilde{V}^T V) = 2 \sum_{i=1}^r (1 - \sigma_i).
\]
Since $0 \le \sigma_i \le 1$, we have $1 - \sigma_i \le 1 - \sigma_i^2$, and therefore
\[
\|\tilde{V} Q - V\|_E^2 \le 2 \sum_{i=1}^r (1 - \sigma_i^2) = 2\bigl(r - \|\tilde{V}^T V\|_E^2\bigr) = 2\, s(V, \tilde{V})^2,
\]
so $\|\tilde{V} Q - V\|_E \le \sqrt{2}\, s(V, \tilde{V})$. Because $\lambda_1 \ge \dots \ge \lambda_r > \lambda_{r+1} \ge \dots \ge \lambda_n$ are separated by $\gamma = \lambda_r - \lambda_{r+1} > 0$, applying Theorem~\ref{theorem:mixed-spectrum-rotation} with separation $\gamma$ together with Lemma~\ref{lemma:matrix-norm-eig-stability}(a) yields $s(V, \tilde{V}) \le \|EV\|_E / \gamma \le \min(\sqrt{r}\|E\|_2, \|E\|_E) / \gamma$. Multiplying by $\sqrt{2}$ completes the proof.
