+++
title = "Chromatic number lower bound via positive and negative squared adjacency spectral sums"
kind = "claim"
deps = ["graph-signed-spectral-energy-def"]
+++

## Statement

Using the chromatic number $\gamma(H)$ and signed squared spectral sums $E_+(H), E_-(H)$ from `graph-signed-spectral-energy-def`, for every finite simple undirected graph $H = (W, F)$ with at least one edge ($|F| \ge 1$, not assumed connected or regular), both $E_+(H)$ and $E_-(H)$ are strictly positive, and
$$\gamma(H) \ge 1 + \max\!\left(\frac{E_+(H)}{E_-(H)},\, \frac{E_-(H)}{E_+(H)}\right).$$

## Proof
