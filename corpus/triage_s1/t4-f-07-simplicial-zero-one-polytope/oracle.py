#!/usr/bin/env python3
import sys
import numpy as np
from scipy.spatial import ConvexHull


def is_centrally_symmetric(pts):
    # If centrally symmetric, center MUST be the mean of V
    pts_set = {tuple(int(x) for x in row) for row in pts}
    double_c = [sum(row[j] for row in pts_set) * 2 for j in range(len(pts[0]))]
    n = len(pts_set)
    if any(val % n != 0 for val in double_c):
        return False
    two_c = tuple(val // n for val in double_c)
    return all(tuple(two_c[j] - v[j] for j in range(len(v))) in pts_set for v in pts_set)


def verify_simplicial_01(pts):
    pts = np.asarray(pts, dtype=int)
    n, d = pts.shape
    assert np.all((pts == 0) | (pts == 1))
    assert np.linalg.matrix_rank(pts - pts[0]) == d
    hull = ConvexHull(pts.astype(float))
    assert len(hull.vertices) == n
    # Deduplicate facet hyperplanes cleanly via their vertex-index sets on the facet
    facet_sets = set()
    for eq in hull.equations:
        normal, offset = eq[:-1], eq[-1]
        vals = pts @ normal + offset
        assert np.max(vals) < 1e-8
        on_facet = frozenset(int(i) for i in range(n) if abs(vals[i]) < 1e-7)
        assert len(on_facet) >= d
        facet_sets.add(on_facet)
    # Check exact simpliciality: every distinct facet has strictly d vertices (and rank d-1)
    for fset in facet_sets:
        if len(fset) != d:
            return False, len(facet_sets)
    return True, len(facet_sets)


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        V7 = [
            (0, 0, 1, 0, 1, 1, 0),
            (1, 0, 1, 1, 1, 0, 1),
            (1, 0, 0, 0, 1, 0, 0),
            (1, 0, 0, 1, 0, 1, 0),
            (0, 1, 1, 1, 0, 0, 0),
            (1, 1, 0, 0, 0, 0, 1),
            (0, 0, 1, 0, 0, 0, 1),
            (0, 0, 0, 1, 1, 0, 0),
            (0, 1, 0, 0, 0, 1, 0),
            (1, 0, 0, 1, 1, 1, 1),
            (1, 1, 0, 1, 1, 1, 0),
            (0, 1, 1, 0, 1, 0, 1),
            (1, 1, 1, 0, 0, 1, 1),
            (0, 1, 1, 1, 0, 1, 1),
        ]
        assert len(V7) == 14
        simp, n_facets = verify_simplicial_01(V7)
        assert simp and n_facets == 136
        assert not is_centrally_symmetric(V7)
        # Negative check: d = 3 simplicial 0/1-polytope with 6 vertices (all pairs except (0,0,0) and (1,1,1))
        V3 = [(1, 0, 0), (0, 1, 0), (0, 0, 1), (0, 1, 1), (1, 0, 1), (1, 1, 0)]
        simp3, nf3 = verify_simplicial_01(V3)
        assert simp3 and nf3 == 8 and is_centrally_symmetric(V3)
        print("OK t4-f-07", n_facets)
