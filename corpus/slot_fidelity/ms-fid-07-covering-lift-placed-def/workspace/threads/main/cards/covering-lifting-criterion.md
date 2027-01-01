+++
title = "Continuous Lifting Into Covering Spaces"
kind = "claim"
deps = ["main/def-admissible-domain"]
+++

## Statement
Let $p : (\tilde{X}, \tilde{x}_0) \to (X, x_0)$ be a covering map and let $f : (Y, y_0) \to (X, x_0)$ be a continuous map from an admissible space $Y$.
Then a continuous lift $\tilde{f} : (Y, y_0) \to (\tilde{X}, \tilde{x}_0)$ satisfying $p \circ \tilde{f} = f$ exists if and only if $f_*(\pi_1(Y, y_0)) \subseteq p_*(\pi_1(\tilde{X}, \tilde{x}_0))$.

## Proof
Necessity is immediate from functoriality of $\pi_1$. For sufficiency, lift paths from $y_0$ to $y$; path-independence follows from $f_*(\pi_1(Y, y_0)) \subseteq p_*(\pi_1(\tilde{X}, \tilde{x}_0))$, and continuity uses local path-connectedness of $Y$ together with evenly covered neighborhoods in $X$.
