+++
title = "Sharp representability threshold for two coprime generators over the natural numbers"
kind = "claim"
conventions = ["nat_zero"]

[[checks]]
id = "check-coprime-semigroup"
kind = "sanity"
path = "checks/check-coprime-semigroup.py"
+++

## Statement

Let $a, b \ge 2$ be coprime integers. Every integer $n \ge (a - 1)(b - 1)$ can be expressed as $n = a x + b y$ with $x, y \in \mathbb{N}$, whereas the integer $n_0 = a b - a - b$ cannot be expressed in this form.

## Proof

1. Recall from the pinned convention `nat_zero` that $\mathbb{N} = \{0, 1, 2, \dots\}$ includes $0$.
2. Fix any integer $n \ge (a - 1)(b - 1) = a b - a - b + 1$. Since $\gcd(a, b) = 1$, multiplication by $a$ permutes the residue classes modulo $b$, so there exists a unique integer $x \in \{0, 1, \dots, b - 1\}$ such that $a x \equiv n \pmod{b}$. In particular, $x \in \mathbb{N}$ and $y := (n - a x) / b \in \mathbb{Z}$.
3. Because $x \le b - 1$ and $n \ge a b - a - b + 1$, we obtain
   $$b y = n - a x \ge (a b - a - b + 1) - a(b - 1) = 1 - b > -b.$$
   Dividing by $b > 0$ gives $y > -1$. Since $y$ is an integer, $y \ge 0$, so $y \in \mathbb{N}$ and $n = a x + b y$ is a valid representation (including the boundary case $y = 0$ whenever $a \mid n$).
4. Conversely, suppose for contradiction that $a b - a - b = a x + b y$ for some $x, y \in \mathbb{N}$. Adding $a + b$ to both sides yields $a(x + 1) + b(y + 1) = a b$.
5. Hence $b \mid a(x + 1)$ and $a \mid b(y + 1)$. Because $\gcd(a, b) = 1$, it follows that $b \mid (x + 1)$ and $a \mid (y + 1)$. Since $x, y \ge 0$, we have $x + 1 \ge 1$ and $y + 1 \ge 1$, which forces $x + 1 \ge b$ and $y + 1 \ge a$.
6. Substituting these lower bounds gives $a b = a(x + 1) + b(y + 1) \ge a b + b a = 2 a b$, contradicting $a b > 0$. Therefore $a b - a - b$ admits no representation $a x + b y$ with $x, y \in \mathbb{N}$.
