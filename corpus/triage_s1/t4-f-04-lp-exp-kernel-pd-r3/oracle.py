#!/usr/bin/env python3
from itertools import product
import sys
import numpy as np


def gram_min_eig(pts, p):
    pts = np.asarray(pts, dtype=float)
    diff = pts[:, None, :] - pts[None, :, :]
    if p == np.inf:
        dist = np.max(np.abs(diff), axis=2)
    else:
        dist = np.sum(np.abs(diff) ** p, axis=2) ** (1.0 / p)
    K = np.exp(-dist)
    return float(np.linalg.eigvalsh(K)[0])


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        # p = infty in R^3 (14 points)
        cube = list(product([-1.0, 1.0], repeat=3))
        octa = [(2.0, 0.0, 0.0), (-2.0, 0.0, 0.0), (0.0, 2.0, 0.0), (0.0, -2.0, 0.0), (0.0, 0.0, 2.0), (0.0, 0.0, -2.0)]
        pts_inf = np.array(cube + octa) / 5.0
        l_inf = gram_min_eig(pts_inf, np.inf)
        assert l_inf < -0.1
        # Smooth p = 4 in R^3 (27 points)
        pts_4 = np.array(list(product([-1.0, 0.0, 1.0], repeat=3))) / 20.0
        l_4 = gram_min_eig(pts_4, 4.0)
        assert l_4 < -0.01
        # Negative check: R^2 with p = infty and R^3 with p = 2 are always PSD
        rng = np.random.default_rng(17)
        for _ in range(15):
            assert gram_min_eig(rng.normal(size=(16, 2)), np.inf) >= -1e-10
            assert gram_min_eig(rng.normal(size=(16, 3)), 2.0) >= -1e-10
        print("OK t4-f-04", l_inf, l_4)
