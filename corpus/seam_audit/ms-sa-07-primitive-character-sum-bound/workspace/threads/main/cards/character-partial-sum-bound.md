+++
title = "Uniform Upper Bound on Character Partial Sums"
kind = "claim"
deps = ["main/character-sum-separability"]
+++

## Statement
For all integers $M \in \mathbb{Z}$ and $N \ge 1$, the partial sum $S(M, N) := \sum_{n=M+1}^{M+N} \chi(n)$ satisfies
\[
|S(M, N)| \le \sqrt{q}\bigl(1 + \log(q/2)\bigr).
\]

## Proof
Because $\chi$ is periodic modulo $q$ and non-principal, $\sum_{n=1}^q \chi(n) = 0$ (pick $u \in (\mathbb{Z}/q\mathbb{Z})^\times$ with $\chi(u) \neq 1$ and substitute $n \mapsto un$). Removing full periods of length $q$ reduces without loss of generality to $0 \le N \le q - 1$; if $N = 0$ the bound is trivial, so assume $1 \le N \le q - 1$. Applying Lemma~\ref{lemma:character-sum-separability} to the primitive conjugate character $\overline{\chi}$ gives $\chi(n) = \frac{1}{\tau(\overline{\chi})} \sum_{a=1}^{q-1} \overline{\chi}(a) e^{2\pi i a n / q}$ (the $a = q$ term vanishes since $\overline{\chi}(q) = 0$). Summing over $n = M + 1, \dots, M + N$ and using $|\tau(\overline{\chi})| = \sqrt{q}$ and $|\overline{\chi}(a)| \le 1$ yields
\[
|S(M, N)| \le \frac{1}{\sqrt{q}} \sum_{a=1}^{q-1} \left|\sum_{n=M+1}^{M+N} e^{2\pi i a n / q}\right|.
\]
For each $1 \le a \le q - 1$, the geometric sum has modulus $\left|\frac{e^{2\pi i a N / q} - 1}{e^{2\pi i a / q} - 1}\right| = \frac{|\sin(\pi a N / q)|}{\sin(\pi a / q)} \le \frac{1}{\sin(\pi a / q)}$. Using the symmetry $\sin(\pi (q - a) / q) = \sin(\pi a / q)$, pairing $a$ with $q - a$ for $1 \le a < q/2$ (and noting that when $q = 2m$ is even, the unmatched midpoint $a = m$ contributes $1/\sin(\pi/2) = 1 < 2$) yields
\[
\sum_{a=1}^{q-1} \frac{1}{\sin(\pi a / q)} \le 2 \sum_{a=1}^{\lfloor q/2 \rfloor} \frac{1}{\sin(\pi a / q)}.
\]
By concavity of $\sin$ on $[0, \pi/2]$, we have $\sin(\pi t) \ge 2t$ for all $t \in [0, 1/2]$, so $\frac{1}{\sin(\pi a / q)} \le \frac{q}{2a}$ for $1 \le a \le \lfloor q/2 \rfloor$. Therefore
\[
|S(M, N)| \le \frac{2}{\sqrt{q}} \sum_{a=1}^{\lfloor q/2 \rfloor} \frac{q}{2a} = \sqrt{q} \sum_{a=1}^{\lfloor q/2 \rfloor} \frac{1}{a} \le \sqrt{q}\bigl(1 + \log \lfloor q/2 \rfloor\bigr) \le \sqrt{q}\bigl(1 + \log(q/2)\bigr),
\]
using $\sum_{a=1}^{K} 1/a \le 1 + \int_1^K dx/x = 1 + \log K$ for $K = \lfloor q/2 \rfloor \ge 1$ (valid since $q \ge 3$).
