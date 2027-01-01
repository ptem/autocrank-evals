#!/usr/bin/env python3
import math
import sys
import numpy as np


def fisher_hex_torus(t, N=64, eps=0.2):
    # Parameterize T^2_Lambda by (u, v) in [0, 2pi)^2 where k_1 . x = u, k_2 . x = v, k_3 . x = -(u+v)
    # Dual wavevectors: k_1 = (1, 0), k_2 = (-1/2, sqrt(3)/2), |m k_1 + n k_2|^2 = m^2 + n^2 - m n
    u = np.linspace(0.0, 2.0 * np.pi, N, endpoint=False)
    U, V = np.meshgrid(u, u, indexing="ij")
    f0 = 1.0 + eps * (np.cos(U) + np.cos(V) + np.cos(U + V))
    f0_hat = np.fft.fft2(f0)
    freqs = np.fft.fftfreq(N, d=1.0 / N)
    M, K = np.meshgrid(freqs, freqs, indexing="ij")
    k_sq = M * M + K * K - M * K
    ft_hat = f0_hat * np.exp(-0.5 * t * k_sq)
    ft = np.fft.ifft2(ft_hat).real
    # grad f_t = (i m k_1 + i n k_2) ft_hat -> components:
    # gx = i (m - 0.5 n) ft_hat, gy = i (sqrt(3)/2 n) ft_hat
    gx = np.fft.ifft2(1j * (M - 0.5 * K) * ft_hat).real
    gy = np.fft.ifft2(1j * (0.5 * math.sqrt(3.0) * K) * ft_hat).real
    assert np.min(ft) > 0.0
    # Normalized density on unit-volume torus scales I(t) by constant factor; midpoint log-gap is scale-invariant!
    return float(np.mean((gx * gx + gy * gy) / ft))


def fisher_square_torus(t, N=64, eps=0.2):
    u = np.linspace(0.0, 2.0 * np.pi, N, endpoint=False)
    U, V = np.meshgrid(u, u, indexing="ij")
    f0 = 1.0 + eps * (np.cos(U) + np.cos(V))
    f0_hat = np.fft.fft2(f0)
    freqs = np.fft.fftfreq(N, d=1.0 / N)
    M, K = np.meshgrid(freqs, freqs, indexing="ij")
    ft_hat = f0_hat * np.exp(-0.5 * t * (M * M + K * K))
    ft = np.fft.ifft2(ft_hat).real
    gx = np.fft.ifft2(1j * M * ft_hat).real
    gy = np.fft.ifft2(1j * K * ft_hat).real
    return float(np.mean((gx * gx + gy * gy) / ft))


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        i0_64, im_64, i1_64 = fisher_hex_torus(0.2, 64), fisher_hex_torus(3.2, 64), fisher_hex_torus(6.2, 64)
        i0_96, im_96, i1_96 = fisher_hex_torus(0.2, 96), fisher_hex_torus(3.2, 96), fisher_hex_torus(6.2, 96)
        gap64 = math.log(im_64) - 0.5 * (math.log(i0_64) + math.log(i1_64))
        gap96 = math.log(im_96) - 0.5 * (math.log(i0_96) + math.log(i1_96))
        assert abs(gap64 - gap96) < 1e-8
        assert gap64 > 0.013
        # Negative check: 2D square torus 2-mode density is strictly log-convex
        s0, sm, s1 = fisher_square_torus(0.2, 64), fisher_square_torus(3.2, 64), fisher_square_torus(6.2, 64)
        assert math.log(sm) < 0.5 * (math.log(s0) + math.log(s1)) - 1e-3
        print("OK t4-f-05", gap64)
