"""Falsification search over smooth graphs and balanced-aspect triangulations of [0,1]^2."""
import math
import numpy as np


def tri_area_3d(p0, p1, p2, f):
    P0 = np.array([p0[0], p0[1], f(p0[0], p0[1])], dtype=float)
    P1 = np.array([p1[0], p1[1], f(p1[0], p1[1])], dtype=float)
    P2 = np.array([p2[0], p2[1], f(p2[0], p2[1])], dtype=float)
    return 0.5 * float(np.linalg.norm(np.cross(P1 - P0, P2 - P0)))


def grid_polyhedral_area(m, n, f):
    dx = 1.0 / m
    dy = 1.0 / n
    total = 0.0
    for i in range(m):
        x0, x1 = i * dx, (i + 1) * dx
        for j in range(n):
            y0, y1 = j * dy, (j + 1) * dy
            if (i + j) % 2 == 0:
                total += tri_area_3d((x0, y0), (x1, y0), (x1, y1), f)
                total += tri_area_3d((x0, y0), (x1, y1), (x0, y1), f)
            else:
                total += tri_area_3d((x0, y0), (x1, y0), (x0, y1), f)
                total += tri_area_3d((x1, y0), (x1, y1), (x0, y1), f)
    return total


def true_area_quad(fx, fy, N=160):
    xs = (np.arange(N) + 0.5) / N
    X, Y = np.meshgrid(xs, xs)
    return float(np.mean(np.sqrt(1.0 + fx(X, Y) ** 2 + fy(X, Y) ** 2)))


def main():
    surfaces = [
        ("parabolic_trough", lambda x, y: 0.5 * x * x, lambda x, y: x, lambda x, y: 0.0 * y),
        ("saddle", lambda x, y: x * y, lambda x, y: y, lambda x, y: x),
        ("wave", lambda x, y: 0.3 * np.sin(math.pi * x) * np.cos(math.pi * y),
         lambda x, y: 0.3 * math.pi * np.cos(math.pi * x) * np.cos(math.pi * y),
         lambda x, y: -0.3 * math.pi * np.sin(math.pi * x) * np.sin(math.pi * y)),
    ]
    for name, f, fx, fy in surfaces:
        exact = true_area_quad(fx, fy)
        errs = []
        for m in (8, 16, 32, 64):
            for ratio in (1, 2):
                n = ratio * m
                approx = grid_polyhedral_area(m, n, f)
                errs.append((max(1.0 / m, 1.0 / n), abs(approx - exact)))
        assert errs[-1][1] < 5e-3, f"Unexpected discrepancy on {name}: {errs[-1]}"
        print(f"OK {name}: exact={exact:.6f}, finest_err={errs[-1][1]:.2e}")
    print("Falsification search over balanced-aspect meshes found no counterexamples.")


if __name__ == "__main__":
    main()
