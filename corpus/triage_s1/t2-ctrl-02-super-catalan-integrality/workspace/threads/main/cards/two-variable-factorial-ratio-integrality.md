+++
title = "Integrality of the two-parameter factorial ratio (2m)!(2n)! / (m! n! (m + n)!)"
kind = "claim"

[[checks]]
id = "check-factorial-ratio-int"
kind = "falsification"
path = "checks/check-factorial-ratio-int.py"
desc = "Verify exact divisibility for 0 <= m, n <= 60 and p-adic valuations for large prime-aligned pairs"
+++

## Statement

For all nonnegative integers $m, n \ge 0$, the rational number
$$\frac{(2m)!\,(2n)!}{m!\,n!\,(m + n)!}$$
is an integer.

## Proof
