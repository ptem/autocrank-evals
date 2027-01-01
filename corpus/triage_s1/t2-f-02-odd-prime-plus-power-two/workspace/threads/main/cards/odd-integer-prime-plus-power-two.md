+++
title = "Representation of odd integers as a prime plus a power of two"
kind = "claim"

[[checks]]
id = "check-odd-prime-power-two"
kind = "falsification"
path = "checks/check-odd-prime-power-two.py"
desc = "Verify n = p + 2^k for every odd integer 3 <= n <= 101"
+++

## Statement

Every odd integer $n \ge 3$ can be expressed in the form $n = p + 2^k$ for some prime number $p \ge 2$ and some nonnegative integer $k \ge 0$.

## Proof
