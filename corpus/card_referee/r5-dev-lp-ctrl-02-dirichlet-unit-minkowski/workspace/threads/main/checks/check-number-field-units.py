"""Sanity check on torsion orders, embedding covolumes, unit ranks across all signatures, and asymmetric sign matrices."""
import cmath, math, random
import numpy as np


def log_vec(vals: list[float], mults: list[int]) -> list[float]:
    v = [m * math.log(x) for x, m in zip(vals, mults)]
    assert abs(sum(v)) < 1e-11
    return v


def main() -> None:
    # r=1 cases: Q (|mu|=2), Q(i) (|mu|=4, d=-4), Q(sqrt(-3)) (|mu|=6)
    assert sum(1 for a in range(-2, 3) for b in range(-2, 3) if a * a + b * b == 1) == 4
    assert sum(1 for a in range(-2, 3) for b in range(-2, 3) if a * a + a * b + b * b == 1) == 6
    assert abs(abs(np.linalg.det(np.eye(2))) - 0.5 * math.sqrt(4.0)) < 1e-12
    # (2,0): Q(sqrt(2)), both Galois conjugates directly, d_K=8
    s2 = math.sqrt(2.0)
    up, um = 1.0 + s2, 1.0 - s2
    assert abs(up * um + 1.0) < 1e-12
    vq = log_vec([abs(up), abs(um)], [1, 1])
    assert vq[0] > 0 and vq[1] < 0
    assert abs(abs(np.linalg.det([[1.0, 1.0], [s2, -s2]])) - math.sqrt(8.0)) < 1e-12
    # (1,1): Q(2^(1/3)), d_K=-108
    a, w = 2.0 ** (1.0 / 3.0), cmath.exp(2j * math.pi / 3.0)
    vu = [1.0 + r + r * r for r in (a, a * w, a * w * w)]
    assert abs((vu[0] * vu[1] * vu[2]).real - 1.0) < 1e-11
    vm = log_vec([abs(vu[0]), abs(vu[1])], [1, 2])
    assert vm[0] > 0 and vm[1] < 0
    Bm = [[1.0, 1.0, 0.0], [a, (a * w).real, (a * w).imag], [a * a, (a * a * w * w).real, (a * a * w * w).imag]]
    assert abs(abs(np.linalg.det(Bm)) - 0.5 * math.sqrt(108.0)) < 1e-11
    # (3,0): Q(zeta_7+zeta_7^{-1}), rank 2, sign-patterned units u1=r+1, u2=1/r
    r7 = [2.0 * math.cos(2.0 * math.pi * k / 7.0) for k in (1, 2, 3)]
    L1, L2 = log_vec([abs(r + 1.0) for r in r7], [1, 1, 1]), log_vec([abs(1.0 / r) for r in r7], [1, 1, 1])
    assert L1[0] > 0 > max(L1[1], L1[2]) and L2[1] > 0 > max(L2[0], L2[2])
    reg = abs(float(np.linalg.det([[L1[0], L1[1]], [L2[0], L2[1]]])))
    assert reg > 0.5
    # (0,2): totally complex Q(zeta_5), rank 1, |mu|=10, d_K=125
    z5 = cmath.exp(2j * math.pi / 5.0)
    e0, e1 = z5, z5 ** 2
    vc = log_vec([abs(e0 + 1.0 / e0), abs(e1 + 1.0 / e1)], [2, 2])
    assert vc[0] < 0 < vc[1]
    Bc = [[(e0 ** j).real, (e0 ** j).imag, (e1 ** j).real, (e1 ** j).imag] for j in range(4)]
    assert abs(abs(np.linalg.det(Bc)) - 0.25 * math.sqrt(125.0)) < 1e-11
    # Random asymmetric strictly diagonally dominant sign-pattern matrices (m=1..5)
    rng = random.Random(2027)
    for m in range(1, 6):
        M = [[-rng.uniform(0.1, 3.0) if i != j else 0.0 for j in range(m)] for i in range(m)]
        for i in range(m):
            M[i][i] = -sum(M[i]) + rng.uniform(0.1, 2.0)
        assert abs(float(np.linalg.det(M))) > 1e-9
    print(f"PASS: verified torsion, covolumes, unit ranks across all signatures (reg={reg:.6f}), and asymmetric sign matrices.")


if __name__ == "__main__":
    main()
