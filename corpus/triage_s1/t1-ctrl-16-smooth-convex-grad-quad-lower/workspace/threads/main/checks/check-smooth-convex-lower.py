import numpy as np

rng = np.random.default_rng(8)

# 1. Log-sum-exp smooth convex functions (Hessian <= I, so L = 1)
for d in (1, 3, 6):
    for _ in range(40):
        A = rng.normal(size=(5, d))
        # Scale rows so max row norm <= 1 => Hessian <= I => L = 1
        norms = np.linalg.norm(A, axis=1, keepdims=True)
        A = A / np.maximum(norms, 1.0)
        def f_and_g(z):
            u = A @ z
            m = np.max(u)
            e = np.exp(u - m)
            s = np.sum(e)
            val = m + np.log(s)
            grad = (e / s) @ A
            return float(val), grad
        x = rng.normal(size=d)
        y = rng.normal(size=d)
        fx, gx = f_and_g(x)
        fy, gy = f_and_g(y)
        lhs = fy - fx - float(np.dot(gx, y - x))
        rhs = 0.5 * float(np.sum((gy - gx) ** 2))
        assert lhs >= rhs - 1e-10

# 2. Sharp non-quadratic C^{1,1} equality case: f(x) = (L/2) max(x, 0)^2 for x <= 0 <= y
L = 3.5
for x, y in ((-2.0, 1.5), (-0.5, 4.0), (0.0, 2.0)):
    fx = 0.5 * L * max(x, 0.0) ** 2
    fy = 0.5 * L * max(y, 0.0) ** 2
    gx = L * max(x, 0.0)
    gy = L * max(y, 0.0)
    lhs = fy - fx - gx * (y - x)
    rhs = ((gy - gx) ** 2) / (2.0 * L)
    assert np.isclose(lhs, rhs, atol=1e-12)

print("PASS: smooth convex gradient-difference lower bound and sharp C^{1,1} equality verified.")
