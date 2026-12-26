import sympy

def f_inv(x, y, z):
    if x < y - z:
        return (x + 2 * z, z, y - x - z)
    elif x < 2 * y:
        return (2 * y - x, y, x - y + z)
    else:
        return (x - 2 * y, x - y + z, y)

for p in sympy.primerange(5, 500):
    if p % 4 != 1:
        continue
    S = set()
    x = 1
    while x * x < p:
        rem = p - x * x
        if rem % 4 == 0:
            yz = rem // 4
            for y in range(1, int(yz ** 0.5) + 1):
                if yz % y == 0:
                    z = yz // y
                    S.add((x, y, z))
                    S.add((x, z, y))
        x += 1
    fixed_f = []
    fixed_g = []
    for t in S:
        ft = f_inv(*t)
        assert ft in S and f_inv(*ft) == t
        if ft == t:
            fixed_f.append(t)
        if t[1] == t[2]:
            fixed_g.append(t)
    assert fixed_f == [(1, 1, (p - 1) // 4)]
    assert len(S) % 2 == 1 and len(fixed_g) >= 1
    for x, y, z in fixed_g:
        assert x * x + (2 * y) ** 2 == p

print("PASS: verified piecewise involution and two-squares decomposition for all p=1 mod 4 < 500")
