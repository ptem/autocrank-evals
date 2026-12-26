#!/usr/bin/env python3
"""Oracle for t1-f-20-half-order-entropy-power-add."""
import math
import sys
import numpy as np


def n_half_discrete_conv(pdf_fn, L=20.0, M=4000):
    xs = np.linspace(-L, L, M)
    dx = xs[1] - xs[0]
    f = pdf_fn(xs)
    f = f / (np.sum(f) * dx)
    nx = (np.sum(np.sqrt(np.maximum(f, 0.0))) * dx) ** 4
    conv = np.convolve(f, f, mode="full") * dx
    nsum = (np.sum(np.sqrt(np.maximum(conv, 0.0))) * dx) ** 4
    return float(nsum), float(2.0 * nx)


def check_witness(beta):
    if beta <= 0:
        return False
    nsum, rhs = n_half_discrete_conv(lambda x: np.exp(-np.abs(x) ** beta))
    return nsum < rhs - 1.0


def discover_counterexample():
    # Scan generalized Gaussian family f(x) proportional to exp(-|x|^beta)
    for beta in (2.0, 1.5, 1.2, 1.0, 0.8):
        if check_witness(beta):
            return beta
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        beta = discover_counterexample()
        assert check_witness(beta)
        # Gaussian (beta = 2) achieves exact equality
        assert not check_witness(2.0)
        print("OK t1-f-20", beta, n_half_discrete_conv(lambda x: np.exp(-np.abs(x) ** beta)))
