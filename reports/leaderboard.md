# autocrank-evals Community Leaderboard

Generated deterministically from verified append-only bundles under `submissions/`. Official tables require complete locked `holdout` splits at `k >= 3` with zero isolation breaches and matching per-slice manifest digests. Local community submissions are self-attested: CI verifies locked holdout completeness, PII/secret hygiene, and deterministic re-scoring from `results.jsonl.gz`.

To compare any two submissions with paired bootstrap 95% CIs and exact McNemar p-values:

```bash
autocrank-evals compare submissions/<baseline> submissions/<candidate>
```

## Official Holdout Leaderboard (`k >= 3`)

_No official `v0.5.5+` submissions recorded under `submissions/` yet. See [CONTRIBUTING.md](../CONTRIBUTING.md) to submit a run._

## Exploratory, Partial, and Ablation Runs

_No exploratory submissions yet._
