"""Falsification search over smooth graphs and minimum-angle-conforming meshes on [0,1]^2."""
import math
import numpy as np


def tri_area_3d(p0, p1, p2, f):
    P0 = np.array([p0[0], p0[1], f(p0[0], p0[1])], dtype=float)
    P1 = np.array([p1[0], p1[1], f(p1[0], p1[1])], dtype=float)
    P2 = np.array([p2[0], p2[1], f(p2[0], p2[1])], dtype=float)
    return 0.5 * float(np.linalg.norm(np.cross(P1 - P0, P2 - P0)))


def min_angle_2d(p0, p1, p2):
    pts = [np.array(p0, dtype=float), np.array(p1, dtype=float), np.array(p2, dtype=float)]
    angles = []
    for k in range(3):
        u = pts[(k + 1) % 3] - pts[k]
        v = pts[(k + 2) % 3] - pts[k]
        cos_a = np.clip(np.dot(u, v) / (np.linalg.norm(u) * np.linalg.norm(v)), -1.0, 1.0)
        angles.append(math.acos(float(cos_a)))
    return min(angles)


def perturbed_mesh_stats(m, f, jitter=0.18, seed=7):
    rng = np.random.default_rng(seed)
    dx = 1.0 / m
    grid = np.zeros((m + 1, m + 1, 2), dtype=float)
    for i in range(m + 1):
        for j in range(m + 1):
            x, y = i * dx, j * dx
            if 0 < i < m:
                x += rng.uniform(-jitter, jitter) * dx
            if 0 < j < m:
                y += rng.uniform(-jitter, jitter) * dx
            grid[i, j] = [x, y]
    total = 0.0
    h_max = 0.0
    theta_min = math.pi
    for i in range(m):
        for j in range(m):
            p00, p10, p11, p01 = grid[i, j], grid[i + 1, j], grid[i + 1, j + 1], grid[i, j + 1]
            for a, b, c in ((p00, p10, p11), (p00, p11, p01)):
                total += tri_area_3d(a, b, c, f)
                h_max = max(h_max, float(np.linalg.norm(a - b)), float(np.linalg.norm(b - c)), float(np.linalg.norm(c - a)))
                theta_min = min(theta_min, min_angle_2d(a, b, c))
    return total, h_max, theta_min


def true_area_quad(fx, fy, N=180):
    xs = (np.arange(N) + 0.5) / N
    X, Y = np.meshgrid(xs, xs)
    return float(np.mean(np.sqrt(1.0 + fx(X, Y) ** 2 + fy(X, Y) ** 2)))


def main():
    surfaces = [
        ("parabolic_trough", lambda x, y: 0.5 * x * x, lambda x, y: x, lambda x, y: 0.0 * y, 1.0),
        ("saddle", lambda x, y: x * y, lambda x, y: y, lambda x, y: x, 1.0),
        ("wave", lambda x, y: 0.3 * np.sin(math.pi * x) * np.cos(math.pi * y),
         lambda x, y: 0.3 * math.pi * np.cos(math.pi * x) * np.cos(math.pi * y),
         lambda x, y: -0.3 * math.pi * np.sin(math.pi * x) * np.sin(math.pi * y),
         0.6 * math.pi * math.pi),
    ]
    for name, f, fx, fy, M2 in surfaces:
        exact = true_area_quad(fx, fy)
        for m in (8, 16, 32):
            approx, h_k, theta = perturbed_mesh_stats(m, f, seed=100 + m)
            bound = (1.0 + 2.0 / math.sin(theta)) * M2 * h_k
            err = abs(approx - exact)
            assert err <= bound + 1e-4, f"Bound violated on {name} m={m}: err={err} > {bound}"
        print(f"OK {name}: finest err={err:.2e} <= theoretical bound {bound:.3f} (min_angle={math.degrees(theta):.1f} deg)")
    print("Falsification search over minimum-angle-conforming meshes found no counterexamples.")


if __name__ == "__main__":
    main()
