+++
title = "Chromatic number lower bound via positive and negative squared adjacency spectral sums"
kind = "claim"
deps = ["graph-signed-spectral-energy-def"]
+++

## Statement

Using the chromatic number $\chi(G)$ and signed squared spectral sums $s^+(G), s^-(G)$ from `graph-signed-spectral-energy-def`, for every finite simple undirected graph $G = (V, E)$ with at least one edge ($|E| \ge 1$, not assumed connected or regular), both $s^+(G)$ and $s^-(G)$ are strictly positive, and
$$\chi(G) \ge 1 + \max\!\left(\frac{s^+(G)}{s^-(G)},\, \frac{s^-(G)}{s^+(G)}\right).$$

## Proof
