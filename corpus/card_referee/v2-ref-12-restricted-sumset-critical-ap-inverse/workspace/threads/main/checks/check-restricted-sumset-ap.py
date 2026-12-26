from itertools import combinations

def is_ap(S, p):
    k = len(S)
    if k <= 2:
        return True
    S_set = set(S)
    for d in range(1, p):
        for a in S:
            if all((a + j * d) % p in S_set for j in range(k)):
                return True
    return False

checked = 0
for rA in combinations(range(1, 7), 2):
    A = (0,) + rA
    for B in combinations(range(7), 4):
        res = {(a + b) % 7 for a in A for b in B if a != b}
        if len(res) == 5:
            assert is_ap(A, 7) or is_ap(B, 7), f"p=7 fail: {A}, {B}"
            checked += 1

for rA in combinations(range(1, 11), 2):
    A = (0,) + rA
    if is_ap(A, 11):
        continue
    for B in combinations(range(11), 7):
        if is_ap(B, 11):
            continue
        res = {(a + b) % 11 for a in A for b in B if a != b}
        assert len(res) > 8, f"p=11 non-boundary fail: {A}, {B}"
        checked += 1

print(f"PASS: checked p=7 exhaustively and p=11 non-boundary ({checked} cases)")
