"""Exact finite-graph sanity check for the four-point connected correlation upper and lower bounds."""
import itertools
import math


def check_graph(n: int, edges: list[tuple[int, int, float]]) -> None:
    weights = []
    configs = list(itertools.product((-1, 1), repeat=n))
    for sig in configs:
        energy = sum(J * sig[u] * sig[v] for u, v, J in edges)
        weights.append(math.exp(energy))
    Z = sum(weights)

    def corr(verts: tuple[int, ...]) -> float:
        acc = 0.0
        for sig, w in zip(configs, weights):
            prod = 1
            for v in verts:
                prod *= sig[v]
            acc += w * prod
        return acc / Z

    # Test all 4-tuples of vertices (distinct and coincident)
    for x1, x2, x3, x4 in itertools.product(range(n), repeat=4):
        c1234 = corr((x1, x2, x3, x4))
        p1 = corr((x1, x2)) * corr((x3, x4))
        p2 = corr((x1, x3)) * corr((x2, x4))
        p3 = corr((x1, x4)) * corr((x2, x3))
        u4 = c1234 - p1 - p2 - p3
        lo = -2.0 * min(p1, p2, p3)
        assert u4 <= 1e-12, f"Upper bound failed: u4={u4}"
        assert u4 >= lo - 1e-12, f"Lower bound failed: u4={u4} < lo={lo}"


def main() -> None:
    graphs = [
        (4, [(0, 1, 0.4), (1, 2, 0.7), (2, 3, 0.5)]),                                # Path P_4
        (4, [(0, 1, 0.5), (1, 2, 0.6), (2, 3, 0.4), (3, 0, 0.8)]),                   # Cycle C_4
        (4, [(0, 1, 0.3), (0, 2, 0.5), (0, 3, 0.2), (1, 2, 0.4), (1, 3, 0.6), (2, 3, 0.7)]),  # K_4
        (5, [(0, 1, 0.4), (1, 2, 0.5), (2, 3, 0.3), (3, 0, 0.6), (0, 4, 0.7), (2, 4, 0.5)]),  # 5-vertex cycle+chord
        (4, [(0, 1, 0.8), (2, 3, 0.9)]),                                             # Disconnected
    ]
    for n, edges in graphs:
        check_graph(n, edges)
    print(f"PASS: verified exact two-sided U_4 bounds across all 4-tuples on {len(graphs)} ferromagnetic graphs.")


if __name__ == "__main__":
    main()
