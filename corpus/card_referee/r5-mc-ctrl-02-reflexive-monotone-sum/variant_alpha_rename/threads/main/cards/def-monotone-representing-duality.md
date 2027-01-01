+++
title = "Maximally monotone operator, duality mapping, and convex representing function"
kind = "definition"
+++

## Statement

On a real Banach space $E$, a set-valued operator $T : E \rightrightarrows E^*$ is *monotone* if $\langle x - y, x^* - y^* \rangle \ge 0$ for all $(x, x^*), (y, y^*) \in \operatorname{gr}(T)$, and *maximally monotone* if its graph is not properly contained in any monotone graph. Its canonical representing function is $\Phi_T(x, x^*) := \sup_{(y, y^*) \in \operatorname{gr}(T)} (\langle x, y^* \rangle + \langle y, x^* \rangle - \langle y, y^* \rangle)$, and the duality mapping is $J(x) := \{x^* \in E^* : \|x^*\|^2 = \|x\|^2 = \langle x, x^* \rangle\}$.
