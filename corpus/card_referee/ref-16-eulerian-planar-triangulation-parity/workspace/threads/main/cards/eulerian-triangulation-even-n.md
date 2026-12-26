+++
title = "Even vertex count of nontrivial simple Eulerian planar triangulations"
kind = "claim"

[[checks]]
id = "check-eulerian-tri"
kind = "falsification"
path = "checks/check-eulerian-tri.py"
description = "Check small orders n <= 8 for simple Eulerian planar triangulations"
+++

## Statement

Let $G$ be a simple planar triangulation on $n \ge 4$ vertices (a simple maximal planar graph with $3n - 6$ edges) such that every vertex of $G$ has even degree.
Then $n$ is even.

## Proof

Because $G$ is a simple planar triangulation on $n \ge 4$ vertices, its minimum degree is at least $3$; since all degrees are even, every vertex has degree at least $4$, and $2|E| = 6n - 12$.
Thus $4n \le 6n - 12$, giving $n \ge 6$. At $n = 6$ the unique example is the octahedron ($4$-regular), while at $n = 7$ the only admissible even degree sequence is $(6, 4, 4, 4, 4, 4, 4)$, which forces a universal vertex whose neighborhood $C_6$ cannot be triangulated by adding one chord per vertex of $C_6$.
For any $n > 6$, contracting an edge incident to a degree-$4$ vertex and merging the resulting parallel edges reduces the triangulation by removing an adjacent pair of vertices while preserving even degrees.
By induction down to the octahedron ($n = 6$), every simple Eulerian planar triangulation with $n \ge 4$ has an even number of vertices.
