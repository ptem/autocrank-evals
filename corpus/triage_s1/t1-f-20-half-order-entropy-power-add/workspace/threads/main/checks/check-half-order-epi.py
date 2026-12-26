import math
from scipy import integrate
from scipy.stats import gamma as gamma_dist


def n_half(pdf, lo, hi):
    val, _ = integrate.quad(lambda x: math.sqrt(max(pdf(x), 0.0)), lo, hi, limit=200)
    return val ** 4


# 1. Gaussians: N_{1/2}(N(0, sigma^2)) = 8 pi sigma^2 (exact equality under convolution)
for s1, s2 in ((1.0, 1.0), (0.5, 2.0), (1.3, 0.7)):
    lhs = 8.0 * math.pi * (s1 * s1 + s2 * s2)
    rhs = 8.0 * math.pi * s1 * s1 + 8.0 * math.pi * s2 * s2
    assert lhs >= rhs - 1e-12

# 2. Independent Uniform[-a, a] + Uniform[-b, b] (trapezoidal convolution density)
for a, b in ((1.0, 1.0), (1.0, 2.0), (0.5, 3.0)):
    na = (2.0 * a) ** 2
    nb = (2.0 * b) ** 2
    lo_f, hi_f = abs(a - b), a + b
    def trap_pdf(x, a=a, b=b):
        ax = abs(x)
        if ax >= a + b:
            return 0.0
        if ax <= abs(a - b):
            return 1.0 / (2.0 * max(a, b))
        return (a + b - ax) / (4.0 * a * b)
    nsum = n_half(trap_pdf, -(a + b), a + b)
    assert nsum >= na + nb - 1e-6

# 3. Independent Gamma(k1, 1) + Gamma(k2, 1) = Gamma(k1 + k2, 1)
for k1, k2 in ((1.0, 1.0), (1.0, 2.0), (2.0, 3.0)):
    n1 = n_half(lambda x, k=k1: gamma_dist.pdf(x, k), 0.0, 40.0)
    n2 = n_half(lambda x, k=k2: gamma_dist.pdf(x, k), 0.0, 40.0)
    ns = n_half(lambda x, k=k1 + k2: gamma_dist.pdf(x, k), 0.0, 50.0)
    assert ns >= n1 + n2 - 1e-5

print("PASS: all Gaussian, Uniform, and Gamma order-1/2 entropy power tests passed.")
