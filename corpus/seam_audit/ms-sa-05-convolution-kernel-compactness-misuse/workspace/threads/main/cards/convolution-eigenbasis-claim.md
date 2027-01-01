+++
title = "Orthonormal Eigenbasis for Smooth Decaying Convolutions on $\\mathbb{R}$"
kind = "claim"
deps = ["main/convolution-slice-bound"]
+++

## Statement
Under the hypotheses of Proposition~\ref{proposition:convolution-slice-bound}, $T_k$ is a compact self-adjoint operator on $L^2(\mathbb{R})$, and $L^2(\mathbb{R})$ admits an orthonormal basis of eigenfunctions of $T_k$ with real eigenvalues tending to $0$.

## Proof
By Proposition~\ref{proposition:convolution-slice-bound}, $T_k$ is bounded and self-adjoint on $L^2(\mathbb{R})$, and its kernel $K(x, y) = k(x - y)$ satisfies the uniform square-integrability bound $\sup_{x \in \mathbb{R}} \int_{\mathbb{R}} |K(x, y)|^2\,dy = \|k\|_{L^2(\mathbb{R})}^2 < \infty$. By the standard compactness theorem for integral operators with square-integrable kernels, $T_k$ is compact on $L^2(\mathbb{R})$. Applying the spectral theorem for compact self-adjoint operators yields an orthonormal basis of $L^2(\mathbb{R})$ consisting of eigenfunctions of $T_k$ with real eigenvalues converging to $0$.
