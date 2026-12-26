import random

rng = random.Random(42)

def check_grid(m):
    # Barycentric integer grid i + j + k = m with i, j, k >= 0
    # Corners: v1=(m,0,0), v2=(0,m,0), v3=(0,0,m)
    verts = [(i, j, m - i - j) for i in range(m + 1) for j in range(m + 1 - i)]
    sigma = {}
    for v in verts:
        i, j, k = v
        if v == (m, 0, 0):
            sigma[v] = 1
        elif v == (0, m, 0):
            sigma[v] = 2
        elif v == (0, 0, m):
            sigma[v] = 3
        elif k == 0:  # edge v1-v2
            sigma[v] = rng.choice([1, 2])
        elif i == 0:  # edge v2-v3
            sigma[v] = rng.choice([2, 3])
        elif j == 0:  # edge v3-v1
            sigma[v] = rng.choice([1, 3])
        else:
            sigma[v] = rng.choice([1, 2, 3])
    tris = []
    for i in range(m):
        for j in range(m - i):
            k = m - i - j
            # Up-pointing triangle
            tris.append(((i, j, k), (i + 1, j, k - 1), (i, j + 1, k - 1)))
            if k >= 2:
                # Down-pointing triangle
                tris.append(((i + 1, j, k - 1), (i, j + 1, k - 1), (i + 1, j + 1, k - 2)))
    triphase = sum(1 for a, b, c in tris if {sigma[a], sigma[b], sigma[c]} == {1, 2, 3})
    assert triphase % 2 == 1

for m in range(1, 9):
    for _ in range(15):
        check_grid(m)

print("PASS: verified odd tri-phase cell count across 120 random simplicial meshes")
