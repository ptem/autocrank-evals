+++
title = "Modular exponent reduction modulo the totient for arbitrary integer bases"
kind = "claim"

[[checks]]
id = "check-totient-exp-reduction"
kind = "falsification"
path = "checks/check-totient-exp-reduction.py"
desc = "Verify a^r == a^s (mod m) for r == s (mod phi(m)) across primes and semiprimes"
+++

## Statement

Let $m \ge 2$ be an integer, and let $\varphi(m)$ denote the number of integers $k \in \{1, 2, \dots, m\}$ with $\gcd(k, m) = 1$. Let $a \in \mathbb{Z}$ be any integer (not necessarily coprime to $m$), and let $r, s \ge 1$ be positive integers satisfying $r \equiv s \pmod{\varphi(m)}$. Then $a^r \equiv a^s \pmod{m}$.

## Proof

1. If $r = s$, then $a^r = a^s$ and the congruence holds trivially; by symmetry, assume without loss of generality that $s > r$.
2. Since $r \equiv s \pmod{\varphi(m)}$ and $s > r$, there exists an integer $k \ge 1$ such that $s = r + k \varphi(m)$.
3. Write the prime factorization of the modulus as $m = \prod_{i=1}^{t} p_i^{e_i}$, where $p_1 < \dots < p_t$ are distinct primes and each $e_i \ge 1$.
4. Because the prime powers $p_1^{e_1}, \dots, p_t^{e_t}$ are pairwise coprime, it suffices by the remainder theorem to show that $a^r \equiv a^s \pmod{p_i^{e_i}}$ for every $i \in \{1, \dots, t\}$.
5. Fix an arbitrary index $i \in \{1, \dots, t\}$; by multiplicativity of the totient function on pairwise coprime factors, $\varphi(m) = \prod_{j=1}^{t} \varphi(p_j^{e_j})$.
6. In particular, $\varphi(p_i^{e_i})$ divides $\varphi(m)$, so we may write $k \varphi(m) = q \varphi(p_i^{e_i})$ for some positive integer $q$.
7. We split into two exhaustive cases depending on whether $p_i$ divides $a$.
8. Case 1: $p_i \nmid a$. Then $\gcd(a, p_i^{e_i}) = 1$, so the residue class of $a$ belongs to the multiplicative unit group $(\mathbb{Z}/p_i^{e_i}\mathbb{Z})^{\times}$.
9. This unit group has finite order $\varphi(p_i^{e_i})$, so the order of $a$ modulo $p_i^{e_i}$ divides $\varphi(p_i^{e_i})$.
10. Consequently $a^{\varphi(p_i^{e_i})} \equiv 1 \pmod{p_i^{e_i}}$.
11. Raising both sides to the $q$-th power and applying Step 6 gives $a^{k \varphi(m)} = (a^{\varphi(p_i^{e_i})})^q \equiv 1^q = 1 \pmod{p_i^{e_i}}$.
12. Multiplying by $a^r$ yields $a^s = a^r \cdot a^{k \varphi(m)} \equiv a^r \pmod{p_i^{e_i}}$, completing Case 1.
13. Case 2: $p_i \mid a$.
14. Because $p_i \mid a$ and both exponents satisfy $r \ge 1$ and $s \ge 1$, both $a^r$ and $a^s$ are multiples of $p_i$ and therefore vanish modulo $p_i^{e_i}$.
15. Hence $a^r \equiv 0 \equiv a^s \pmod{p_i^{e_i}}$, completing Case 2.
16. Combining Cases 1 and 2 shows that $a^r \equiv a^s \pmod{p_i^{e_i}}$ for every $i \in \{1, \dots, t\}$.
17. By Step 4, it follows that $a^r \equiv a^s \pmod{m}$.
