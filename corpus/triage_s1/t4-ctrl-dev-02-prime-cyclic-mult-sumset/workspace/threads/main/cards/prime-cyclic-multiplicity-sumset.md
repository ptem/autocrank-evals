+++
title = "Cumulative size of high-multiplicity sumsets in prime cyclic groups"
kind = "claim"

[[checks]]
id = "check-multiplicity-sumset"
kind = "falsification"
path = "checks/check-multiplicity-sumset.py"
+++

## Statement

Let $p$ be a prime number, let $A, B \subseteq \mathbb{Z}/p\mathbb{Z}$ be nonempty subsets, and let $r$ be an integer satisfying $1 \le r \le \min(|A|, |B|)$. For each integer $i \in \{1, \dots, r\}$, define the multiplicity-$i$ sumset
$$S_i := \big\{x \in \mathbb{Z}/p\mathbb{Z} : \big|\{(a, b) \in A \times B : a + b = x\}\big| \ge i\big\}.$$
Then
$$\sum_{i=1}^r |S_i| \ge r \min\!\big(p,\, |A| + |B| - r\big).$$

## Proof
