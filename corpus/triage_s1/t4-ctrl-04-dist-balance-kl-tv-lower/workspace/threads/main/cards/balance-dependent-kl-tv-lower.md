+++
title = "Distribution-balance refinement of the relative entropy lower bound via total variation"
kind = "claim"

[[checks]]
id = "check-balance-kl-tv"
kind = "falsification"
path = "checks/check-balance-kl-tv.py"
+++

## Statement

Let $m \ge 2$ be an integer, and let $P = (p_1, \dots, p_m)$ and $Q = (q_1, \dots, q_m)$ be probability distributions on $\{1, \dots, m\}$ ($\sum_{i=1}^m p_i = \sum_{i=1}^m q_i = 1$, $p_i \ge 0$) such that $q_i > 0$ for every $i \in \{1, \dots, m\}$. Define the balance parameter $\pi_Q := \max_{A \subseteq \{1, \dots, m\}} \min\!\left(\sum_{i \in A} q_i,\, 1 - \sum_{i \in A} q_i\right) \in (0, \frac{1}{2}]$, the function $\varphi(t) := \frac{1}{1 - 2t} \ln\frac{1 - t}{t}$ for $0 < t < \frac{1}{2}$ with $\varphi(\frac{1}{2}) := 2$, the relative entropy $D(P \parallel Q) := \sum_{i=1}^m p_i \ln(p_i / q_i)$ (with $0 \ln 0 := 0$), and the total variation distance $V(P, Q) := \frac{1}{2}\sum_{i=1}^m |p_i - q_i|$. Then
$$D(P \parallel Q) \ge \varphi(\pi_Q)\, V(P, Q)^2.$$

## Proof
