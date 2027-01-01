+++
title = "Separability and Modulus of Primitive Exponential Sums"
kind = "claim"
deps = []
+++

## Statement
For every integer $n \in \mathbb{Z}$, we have $\sum_{a=1}^{q} \chi(a) e^{2\pi i a n / q} = \overline{\chi(n)}\, \tau(\chi)$, and moreover $|\tau(\chi)|^2 = q$.

## Proof
First suppose $\gcd(n, q) = 1$. As $a$ runs over $(\mathbb{Z}/q\mathbb{Z})^\times$, so does $b = an$, and since $\chi(b) = \chi(a)\chi(n)$ with $|\chi(n)| = 1$ we get $\chi(a) = \overline{\chi(n)}\,\chi(b)$, yielding $\sum_{a=1}^q \chi(a) e^{2\pi i a n / q} = \overline{\chi(n)} \sum_{b=1}^q \chi(b) e^{2\pi i b / q} = \overline{\chi(n)}\,\tau(\chi)$. Now suppose $d := \gcd(n, q) > 1$, so $\overline{\chi(n)} = 0$ and $q_1 := q/d$ is a proper divisor of $q$. By primitivity of $\chi$, there exists $u \in (\mathbb{Z}/q\mathbb{Z})^\times$ with $u \equiv 1 \pmod{q_1}$ and $\chi(u) \neq 1$. Since $q_1 \mid (u - 1)$ implies $q \mid d(u - 1) \mid n(u - 1)$, we have $e^{2\pi i (ua) n / q} = e^{2\pi i a n / q}$ for all $a$. Substituting $a \mapsto ua$ in $S := \sum_{a=1}^q \chi(a) e^{2\pi i a n / q}$ gives $S = \chi(u) S$, hence $S = 0 = \overline{\chi(n)}\,\tau(\chi)$. Finally, summing $|\sum_{a=1}^q \chi(a) e^{2\pi i a n / q}|^2 = |\chi(n)|^2 |\tau(\chi)|^2$ over $n = 1, \dots, q$ gives $\varphi(q) |\tau(\chi)|^2$ on the right, while expanding the square on the left and using $\sum_{n=1}^q e^{2\pi i (a - b) n / q} = q \mathbf{1}_{a \equiv b \pmod q}$ yields $q \sum_{a=1}^q |\chi(a)|^2 = q \varphi(q)$. Dividing by $\varphi(q) \ge 1$ gives $|\tau(\chi)|^2 = q$.
