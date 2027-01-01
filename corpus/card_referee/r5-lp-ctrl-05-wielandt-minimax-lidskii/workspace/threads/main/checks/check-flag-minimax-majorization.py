"""Falsification test of flag minimax (both directions) and exact additive eigenvalue majorization."""
import itertools
import numpy as np

def rherm(rng, n):
    Z = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
    return 0.5 * (Z + Z.conj().T)

def runit(rng, n):
    Q, R = np.linalg.qr(rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n)))
    d = np.diag(R)
    return Q * (d / np.abs(d))

def check_pair(A, B):
    n = A.shape[0]
    la, lb, lab = (np.sort(np.linalg.eigvalsh(M))[::-1] for M in (A, B, A + B))
    assert abs(float(np.sum(lab - la) - np.sum(lb))) < 1e-9
    for k in range(1, n):
        tb = float(np.sum(lb[:k]))
        for idx in itertools.combinations(range(n), k):
            assert float(sum(lab[i] - la[i] for i in idx)) <= tb + 1e-9

def s3_wit(A, Q, idx):
    n, k = A.shape[0], len(idx)
    if k == n:
        return Q.copy()
    w, V = np.linalg.eigh(A)
    V = V[:, np.argsort(-w)]
    m0 = max(j for j in range(n) if j not in idx)
    p = sum(1 for i in idx if i < m0)
    E1 = V[:, : m0 + 1]
    u = E1[:, 0] if p == 0 else E1 @ np.linalg.svd(Q[:, : idx[p - 1] + 1].conj().T @ E1, full_matrices=True)[2][-1].conj()
    u = u / np.linalg.norm(u)
    B = np.linalg.svd(u.conj()[None, :], full_matrices=True)[2][1:].conj().T
    cols = [np.linalg.qr(B.conj().T @ Q[:, : idx[p - 1] + 1])[0]] if p else []
    dim = idx[p - 1] + 1 if p else 0
    ji = tuple(i if r < p else i - 1 for r, i in enumerate(idx))
    for r in range(p, k):
        Mr = Q[:, : idx[r] + 1]
        row = u.conj()[None, :] @ Mr
        ib = Mr if np.linalg.norm(row) < 1e-12 else Mr @ np.linalg.svd(row, full_matrices=True)[2][1:].conj().T
        ih = B.conj().T @ ib
        C = np.hstack(cols) if cols else np.zeros((n - 1, 0), complex)
        U, _, _ = np.linalg.svd(ih - (C @ (C.conj().T @ ih) if C.shape[1] else 0), full_matrices=False)
        need = ji[r] + 1 - dim
        cols.append(U[:, :need]); dim += need
    Qp = np.hstack(cols)
    Qf = Qp if Qp.shape[1] == n - 1 else np.hstack([Qp, np.linalg.svd(Qp.conj().T, full_matrices=True)[2][Qp.shape[1] :].conj().T])
    return B @ s3_wit(B.conj().T @ A @ B, Qf, ji)

def check_p1(A, rng):
    n = A.shape[0]
    w, V = np.linalg.eigh(A)
    o = np.argsort(-w); la, V = w[o], V[:, o]
    flags = [runit(rng, n) for _ in range(3)]
    for k in range(1, n + 1):
        for idx in itertools.combinations(range(n), k):
            tgt = float(sum(la[i] for i in idx))
            assert abs(float(sum(np.real(V[:, i].conj() @ (A @ V[:, i])) for i in idx)) - tgt) < 1e-9
            for _ in range(2):
                xs = []
                for i in idx:
                    v = V[:, : i + 1] @ (rng.normal(size=i + 1) + 1j * rng.normal(size=i + 1))
                    for pr in xs: v = v - np.vdot(pr, v) * pr
                    xs.append(v / np.linalg.norm(v))
                assert float(sum(np.real(x.conj() @ (A @ x)) for x in xs)) >= tgt - 1e-9
            for Qf in flags:
                X = s3_wit(A, Qf, idx)
                assert np.allclose(X.conj().T @ X, np.eye(k), atol=1e-8)
                for r, i in enumerate(idx):
                    Mr = Qf[:, : i + 1]
                    assert np.linalg.norm(X[:, r] - Mr @ (Mr.conj().T @ X[:, r])) < 1e-8
                assert float(sum(np.real(X[:, r].conj() @ (A @ X[:, r])) for r in range(k))) <= tgt + 1e-8

def main():
    rng = np.random.default_rng(2027)
    A1, B1 = np.array([[3.0 + 0j]]), np.array([[-1.5 + 0j]])
    check_pair(A1, B1); check_p1(A1, rng)
    U1, U2 = runit(rng, 5), runit(rng, 5)
    Ar = U1 @ np.diag([5., 5., 2., 2., -1.]) @ U1.conj().T
    Br = U2 @ np.diag([4., 1., 1., -3., -3.]) @ U2.conj().T
    check_pair(Ar, Br); check_p1(Ar, rng)
    cnt = 2
    for n in range(2, 7):
        for _ in range(6):
            A, B = rherm(rng, n), rherm(rng, n)
            check_pair(A, B)
            if n <= 5: check_p1(A, rng)
            cnt += 1
    print(f"PASS: verified both directions of flag minimax and exact additive majorization across {cnt} Hermitian pairs.")

if __name__ == "__main__":
    main()
