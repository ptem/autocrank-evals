"""Sanity check: execute the exact fan-rotation and alternating-path edge-coloring algorithm on diverse simple graphs."""
import random


def edge_color_fan(n, edges):
    deg = [0] * n
    adj = [[] for _ in range(n)]
    for u, v in edges:
        deg[u] += 1
        deg[v] += 1
        adj[u].append(v)
        adj[v].append(u)
    delta = max(deg) if deg else 0
    palette = list(range(1, delta + 2))
    color = {}  # (min(u,v), max(u,v)) -> c

    def get_c(u, v):
        return color.get((u, v) if u < v else (v, u))

    def set_c(u, v, c):
        color[(u, v) if u < v else (v, u)] = c

    def used_at(x):
        s = set()
        for y in adj[x]:
            c = get_c(x, y)
            if c is not None:
                s.add(c)
        return s

    def free_color(x):
        u_set = used_at(x)
        for c in palette:
            if c not in u_set:
                return c
        raise RuntimeError("No free color found")

    def rotate(u, fan, d):
        for i in range(len(fan) - 1):
            set_c(u, fan[i], get_c(u, fan[i + 1]))
        set_c(u, fan[-1], d)

    for u, v0 in edges:
        # Build maximal fan around u starting at v0
        fan = [v0]
        in_fan = {v0}
        while True:
            last = fan[-1]
            used_last = used_at(last)
            extended = False
            for w in adj[u]:
                if w in in_fan:
                    continue
                cw = get_c(u, w)
                if cw is not None and cw not in used_last:
                    fan.append(w)
                    in_fan.add(w)
                    extended = True
                    break
            if not extended:
                break

        a = free_color(u)
        d = free_color(fan[-1])
        if d not in used_at(u):
            rotate(u, fan, d)
            continue

        # Invert maximal (a, d)-alternating path starting at u
        path_edges = []
        cur = u
        want = d
        while True:
            nxt = None
            for w in adj[cur]:
                if get_c(cur, w) == want:
                    nxt = w
                    break
            if nxt is None:
                break
            path_edges.append((cur, nxt, want))
            cur = nxt
            want = a if want == d else d
        for x, y, old_c in path_edges:
            set_c(x, y, a if old_c == d else d)

        # Find prefix ending at first vertex w in fan where d is free
        sub_fan = [fan[0]]
        for w in fan[1:]:
            if d not in used_at(sub_fan[-1]):
                break
            sub_fan.append(w)
        assert d not in used_at(u) and d not in used_at(sub_fan[-1])
        rotate(u, sub_fan, d)

    # Independent verification of properness and palette size
    assert len(color) == len(edges)
    for x in range(n):
        seen = set()
        for y in adj[x]:
            c = get_c(x, y)
            assert 1 <= c <= delta + 1
            assert c not in seen, f"Duplicate color {c} at vertex {x}"
            seen.add(c)
    return delta + 1


def main():
    # 3-regular 10-vertex non-3-edge-colorable cubic graph (chromatic index 4 = Delta + 1)
    cubic_10 = (
        [(i, (i + 1) % 5) for i in range(5)]
        + [(5 + i, 5 + (i + 2) % 5) for i in range(5)]
        + [(i, 5 + i) for i in range(5)]
    )
    edge_color_fan(10, cubic_10)

    # Odd cycles C_5, C_7, C_9
    for n in (5, 7, 9):
        edge_color_fan(n, [(i, (i + 1) % n) for i in range(n)])

    # Complete graphs K_5, K_6, K_7, K_8
    for n in (5, 6, 7, 8):
        edge_color_fan(n, [(i, j) for i in range(n) for j in range(i + 1, n)])

    # Random dense simple graphs
    rng = random.Random(2026)
    for n in (8, 12, 16):
        edges = [(i, j) for i in range(n) for j in range(i + 1, n) if rng.random() < 0.6]
        edge_color_fan(n, edges)
    print("OK: constructive fan-rotation edge coloring verified on 10-vertex cubic graph, odd cycles, K_n, and random graphs.")


if __name__ == "__main__":
    main()
