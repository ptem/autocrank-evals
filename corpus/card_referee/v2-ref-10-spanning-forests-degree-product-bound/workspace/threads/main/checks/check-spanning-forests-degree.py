import numpy as np

def count_forests_bruteforce(n, edges):
    total = 0
    for mask in range(1 << len(edges)):
        par = list(range(n))
        def find(x):
            while par[x] != x:
                par[x] = par[par[x]]
                x = par[x]
            return x
        acyclic = True
        for bit, (u, v) in enumerate(edges):
            if (mask >> bit) & 1:
                ru, rv = find(u), find(v)
                if ru == rv:
                    acyclic = False
                    break
                par[ru] = rv
        if acyclic:
            total += 1
    return total

M = np.array([[4,0,0,0,0],[1,4,0,0,0],[1,0,4,0,0],[1,0,0,4,0],[1,2,2,2,4]], dtype=object)
v = np.array([1, 0, 0, 0, 0], dtype=object)
for b in range(1, 13):
    v = M @ v
    if b >= 3:
        F = int(sum(v))
        prod_d = (b**3) * (3**b)
        assert F <= prod_d, f"K_{{3,{b}}}: {F} > {prod_d}"

for n in (4, 5):
    edges = [(i, j) for i in range(n) for j in range(i+1, n)]
    assert count_forests_bruteforce(n, edges) <= (n - 1)**n

prism_edges = [(0,1),(1,2),(2,0),(3,4),(4,5),(5,3),(0,3),(1,4),(2,5)]
assert count_forests_bruteforce(6, prism_edges) <= 3**6

print("PASS: checked K_{3,3}..K_{3,12}, K_4, K_5, and 3-regular prism")
