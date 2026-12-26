# Verify no simple Eulerian planar triangulation exists for odd n in {5, 7},
# and explicit examples exist for even n in {6, 8}.
def check_triangulation(n, edges):
    assert len(edges) == 3 * n - 6
    deg = [0] * n
    seen = set()
    for u, v in edges:
        assert u != v
        e = (min(u, v), max(u, v))
        assert e not in seen
        seen.add(e)
        deg[u] += 1
        deg[v] += 1
    assert all(d >= 4 and d % 2 == 0 for d in deg)

# n = 5 impossible: 6*5 - 12 = 18 < 4*5 = 20
assert 6 * 5 - 12 < 4 * 5

# n = 6: octahedron
octa = [
    (0,1),(0,2),(0,3),(0,4),(5,1),(5,2),(5,3),(5,4),
    (1,2),(2,3),(3,4),(4,1),
]
check_triangulation(6, octa)

# n = 7: degree sequence must be (6,4,4,4,4,4,4); outer C_6 needs 3 chords,
# each vertex of C_6 already has degree 3 (2 on C_6 + 1 to center), so needs 1 chord.
# Three non-crossing chords of a 6-gon cannot form a perfect matching AND triangulate all faces (a 6-gon triangulation has 3 chords creating two ears, so some vertex gets >= 2 chords).
from itertools import combinations
c6_chords = [(i, j) for i in range(6) for j in range(i + 2, 6) if not (i == 0 and j == 5)]
def crosses(e1, e2):
    a, b = e1
    c, d = e2
    if len({a, b, c, d}) < 4:
        return False
    return (a < c < b < d) or (c < a < d < b)

valid_n7 = 0
for tri in combinations(c6_chords, 3):
    if any(crosses(tri[i], tri[j]) for i in range(3) for j in range(i + 1, 3)):
        continue
    deg = [0] * 6
    for u, v in tri:
        deg[u] += 1
        deg[v] += 1
    if all(d == 1 for d in deg):
        valid_n7 += 1
assert valid_n7 == 0

# n = 8: hexagonal bipyramid (two poles of degree 6 joined to a 6-cycle of degree 4)
bipyramid6 = (
    [(0, i) for i in range(2, 8)]
    + [(1, i) for i in range(2, 8)]
    + [(2,3),(3,4),(4,5),(5,6),(6,7),(7,2)]
)
check_triangulation(8, bipyramid6)
print("PASS: verified n in {5, 6, 7, 8} all satisfy even-n claim")
