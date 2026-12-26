+++
title = "Tightness of the degree lower bound for k-connected graphs with given independence number"
kind = "claim"

[[checks]]
id = "check-kconn-edges"
kind = "falsification"
path = "checks/check-kconn-edges.py"
description = "Check minimum edge count of k-connected graphs with independence number alpha for small parameters"
+++

## Statement

Let $n, \alpha, k$ be integers with $k \ge 3$, $\alpha \ge 2$, and $\max(2\alpha, \alpha + k) \le n \le k\alpha$.
Let $f(n, \alpha, k)$ denote the minimum number of edges over all simple $k$-connected graphs $G$ on $n$ vertices with independence number $\alpha(G) = \alpha$.
Then $f(n, \alpha, k) = \lceil n k / 2 \rceil$.

## Proof

Every $k$-connected graph $G$ on $n$ vertices has minimum degree $\delta(G) \ge k$, so the handshaking lemma gives $2|E(G)| = \sum_{v \in V(G)} d(v) \ge n k$, hence $f(n, \alpha, k) \ge \lceil n k / 2 \rceil$.
Conversely, because $n \ge \alpha + k$, partitioning $V(G)$ into an independent set $I$ of size $\alpha$ and a complementary set $W$ of size $n - \alpha \ge k$, and linking each vertex of $I$ to $k$ vertices of $W$ while adding edges inside $W$ to reach degree $k$ (with one vertex of degree $k+1$ when $nk$ is odd), produces a simple graph with $\lceil nk/2 \rceil$ edges.
Since $n \le k\alpha$ provides enough incidences from $I$ into $W$ to prevent disconnecting cuts of size smaller than $k$ and keeps every independent set of size at most $\alpha$, this construction achieves $f(n, \alpha, k) = \lceil nk/2 \rceil$.
