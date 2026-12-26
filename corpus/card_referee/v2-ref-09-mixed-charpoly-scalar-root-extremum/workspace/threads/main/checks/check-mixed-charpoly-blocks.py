import numpy as np
from math import factorial, comb

def scalar_maxroot(d, m):
    c = [((-1)**r) * comb(d, r) * (factorial(m) / factorial(m - r)) / (m**r)
         if r <= m else 0.0 for r in range(d + 1)]
    return float(max(np.roots(c).real))

checked = 0
for eps in (2/3, 2/5, 1/2):
    for d in range(2, 16):
        m = int(np.ceil(d / eps - 1e-12))
        r_unif = scalar_maxroot(d, m)
        for d1 in range(1, d):
            d2 = d - d1
            m1 = int(np.ceil(d1 / eps - 1e-12))
            m2 = int(np.ceil(d2 / eps - 1e-12))
            if m1 + m2 <= m:
                r_blk = max(scalar_maxroot(d1, m1), scalar_maxroot(d2, m2))
                assert r_blk <= r_unif + 1e-11, f"fail at eps={eps}, d={d}"
                checked += 1

print(f"PASS: checked {checked} block-diagonal configurations for d <= 15")
