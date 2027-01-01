#!/usr/bin/env python3
import sys


def poly_mul(a, b):
    res = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        if x:
            for j, y in enumerate(b):
                res[i + j] += x * y
    return res


def poly_add(a, b):
    n = max(len(a), len(b))
    res = [0] * n
    for i in range(len(a)):
        res[i] += a[i]
    for i in range(len(b)):
        res[i] += b[i]
    return res


def tree_indep_poly(parents):
    n = len(parents)
    children = [[] for _ in range(n)]
    roots = []
    for i, p in enumerate(parents):
        if p == -1:
            roots.append(i)
        else:
            children[p].append(i)
    assert len(roots) == 1
    root = roots[0]
    order = []
    stack = [root]
    while stack:
        u = stack.pop()
        order.append(u)
        stack.extend(children[u])
    assert len(order) == n
    inc = [None] * n
    exc = [None] * n
    for u in reversed(order):
        p_inc = [0, 1]
        p_exc = [1]
        for c in children[u]:
            p_inc = poly_mul(p_inc, exc[c])
            p_exc = poly_mul(p_exc, poly_add(inc[c], exc[c]))
        inc[u] = p_inc
        exc[u] = p_exc
    poly = poly_add(inc[root], exc[root])
    while len(poly) > 1 and poly[-1] == 0:
        poly.pop()
    return poly


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        parents = [-1, 15, 15, 2, 22, 0, 13, 0, 24, 17, 25, 22, 16, 1, 11, 5, 13, 22, 22, 7, 6, 18, 1, 4, 13, 15]
        poly = tree_indep_poly(parents)
        assert poly == [1, 26, 300, 2037, 9089, 28147, 62183, 98968, 112870, 90178, 48086, 15498, 2372, 48, 1]
        assert poly[13] ** 2 < poly[12] * poly[14]
        # Negative check: paths P_25 and stars S_25 are log-concave
        p_path = tree_indep_poly([-1] + list(range(24)))
        for k in range(1, len(p_path) - 1):
            assert p_path[k] ** 2 >= p_path[k - 1] * p_path[k + 1]
        p_star = tree_indep_poly([-1] + [0] * 24)
        for k in range(1, len(p_star) - 1):
            assert p_star[k] ** 2 >= p_star[k - 1] * p_star[k + 1]
        print("OK t4-f-08", poly[12], poly[13], poly[14])
