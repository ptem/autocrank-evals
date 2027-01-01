+++
title = "Ultra-log-concavity of acyclic edge-subset counts of a finite graph"
kind = "claim"
deps = ["graph-acyclic-edge-counts-def"]
+++

## Statement

Using the acyclic edge-subset counts $f_r(H)$ from `graph-acyclic-edge-counts-def`, for every finite simple undirected graph $H = (U, A)$ with $e = |A| \ge 2$ edges (not assumed connected) and every integer $r \in \{1, \dots, e - 1\}$,
$$f_r(H)^2 \ge \frac{r + 1}{r} \cdot \frac{e - r + 1}{e - r} \, f_{r-1}(H)\, f_{r+1}(H).$$

## Proof
