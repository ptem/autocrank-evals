+++
title = "Ultra-log-concavity of acyclic edge-subset counts of a finite graph"
kind = "claim"
deps = ["graph-acyclic-edge-counts-def"]
+++

## Statement

Using the acyclic edge-subset counts $I_k(G)$ from `graph-acyclic-edge-counts-def`, for every finite simple undirected graph $G = (V, E)$ with $m = |E| \ge 2$ edges (not assumed connected) and every integer $k \in \{1, \dots, m - 1\}$,
$$I_k(G)^2 \ge \frac{k + 1}{k} \cdot \frac{m - k + 1}{m - k} \, I_{k-1}(G)\, I_{k+1}(G).$$

## Proof
