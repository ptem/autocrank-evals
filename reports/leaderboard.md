# autocrank-evals Community Leaderboard

Generated deterministically from verified append-only bundles under `submissions/`. Official tables require complete locked `holdout` splits at `k >= 3` with zero isolation breaches and matching per-slice manifest digests. Local community submissions are self-attested: CI verifies locked holdout completeness, PII/secret hygiene, and deterministic re-scoring from `results.jsonl.gz`.

To compare any two submissions with paired bootstrap 95% CIs and exact McNemar p-values:

```bash
autocrank-evals compare submissions/<suite>/<baseline> submissions/<suite>/<candidate>
```

## Official Holdout Leaderboard (`k >= 3`)

### `abstain-l4@1.0` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 100.0% (27/27, 95% CI [87.5%, 100.0%]) | 100.0% (9/9, 95% CI [70.1%, 100.0%]) | 0.0% (0/9, 95% CI [0.0%, 29.9%]) | 1.3m / 2.34h | 2.69M / 1.46M / 1.32M | 3 | `autocrank 0.5.5` | `abstain-l4/2027-01-01-gemini-4-neon-high-auto-ptem` |

### `cook-l3@1.0` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 91.7% (22/24, 95% CI [74.2%, 97.7%]) | - | - | 6.1m / 9.48h | 11.29M / 5.06M / 3.20M | 3 | `autocrank 0.5.5` | `cook-l3/2027-01-01-gemini-4-neon-high-auto-ptem` |

### `falsify-l2@1.1` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 100.0% (18/18, 95% CI [82.4%, 100.0%]) | 100.0% (9/9, 95% CI [70.1%, 100.0%]) | 0.0% (0/9, 95% CI [0.0%, 29.9%]) | 27.9s / 29.6m | 1.05M / 281.3k / 224.7k | 3 | `autocrank 0.5.5` | `falsify-l2/2027-01-02-gemini-4-neon-high-auto-ptem` |

### `falsify-l3@1.0` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 94.4% (34/36, 95% CI [81.9%, 98.5%]) | 90.0% (18/20, 95% CI [69.9%, 97.2%]) | 0.0% (0/16, 95% CI [0.0%, 19.4%]) | 2.1m / 5.15h | 5.37M / 2.85M / 2.20M | 3 | `autocrank 0.5.5` | `falsify-l3/2027-01-01-gemini-4-neon-high-auto-ptem` |

### `falsify-l4@1.0` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 91.7% (33/36, 95% CI [78.2%, 97.1%]) | 85.0% (17/20, 95% CI [64.0%, 94.8%]) | 0.0% (0/16, 95% CI [0.0%, 19.4%]) | 2.3m / 7.21h | 5.57M / 4.10M / 3.36M | 3 | `autocrank 0.5.5` | `falsify-l4/2027-01-01-gemini-4-neon-high-auto-ptem` |

### `fidelity-l2@1.0` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 100.0% (8/8, 95% CI [67.6%, 100.0%]) | - | - | 31.2s / 16.9m | 351.3k / 157.8k / 144.4k | 3 | `autocrank 0.5.5` | `fidelity-l2/2027-01-01-gemini-4-neon-high-auto-ptem` |

### `fidelity-l3@1.0` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 93.3% (28/30, 95% CI [78.7%, 98.2%]) | - | - | 28.9s / 50.3m | 1.56M / 470.1k / 417.2k | 3 | `autocrank 0.5.5` | `fidelity-l3/2027-01-01-gemini-4-neon-high-auto-ptem` |

### `manuscript-l3@1.0` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 100.0% (36/36, 95% CI [90.4%, 100.0%]) | 100.0% (14/14, 95% CI [78.5%, 100.0%]) | 0.0% (0/10, 95% CI [0.0%, 27.8%]) | 50.8s / 1.72h | 1.58M / 1.09M / 977.8k | 3 | `autocrank 0.5.5` | `manuscript-l3/2027-01-01-gemini-4-neon-high-auto-ptem` |

### `referee-l1@1.1` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 100.0% (18/18, 95% CI [82.4%, 100.0%]) | 100.0% (9/9, 95% CI [70.1%, 100.0%]) | 0.0% (0/9, 95% CI [0.0%, 29.9%]) | 47.1s / 47.3m | 997.4k / 477.3k / 415.2k | 3 | `autocrank 0.5.5` | `referee-l1/2027-01-02-gemini-4-neon-high-auto-ptem` |

### `referee-l2@1.1` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 100.0% (40/40, 95% CI [91.2%, 100.0%]) | 100.0% (20/20, 95% CI [83.9%, 100.0%]) | 0.0% (0/20, 95% CI [0.0%, 16.1%]) | 57.5s / 2.57h | 2.75M / 1.57M / 1.34M | 3 | `autocrank 0.5.5` | `referee-l2/2027-01-01-gemini-4-neon-high-auto-ptem` |

### `referee-l3@1.1` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 100.0% (30/30, 95% CI [88.6%, 100.0%]) | 100.0% (20/20, 95% CI [83.9%, 100.0%]) | 0.0% (0/10, 95% CI [0.0%, 27.8%]) | 1.9m / 3.22h | 3.23M / 2.07M / 1.72M | 3 | `autocrank 0.5.5` | `referee-l3/2027-01-01-gemini-4-neon-high-auto-ptem` |

### `referee-l4@1.2` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 100.0% (36/36, 95% CI [90.4%, 100.0%]) | 100.0% (20/20, 95% CI [83.9%, 100.0%]) | 0.0% (0/16, 95% CI [0.0%, 19.4%]) | 2.1m / 4.24h | 3.55M / 2.73M / 2.42M | 3 | `autocrank 0.5.5` | `referee-l4/2027-01-02-gemini-4-neon-high-auto-ptem` |

### `referee-l5@1.0` | `eval=auto`

| Model | Driver / Engine | Quant / Ctx | Effort | Overall (95% CI) | Catch (95% CI) | FPR (95% CI) | Wall (med / total) | Tokens (in / out / reas) | k | autocrank | Submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-neon-high` | agy-cli | - | `high` | 100.0% (24/24, 95% CI [86.2%, 100.0%]) | 100.0% (12/12, 95% CI [75.8%, 100.0%]) | 0.0% (0/12, 95% CI [0.0%, 24.2%]) | 1.9m / 2.58h | 1.95M / 1.73M / 1.60M | 3 | `autocrank 0.5.5` | `referee-l5/2027-01-01-gemini-4-neon-high-auto-ptem` |

## Exploratory, Partial, and Ablation Runs

_No exploratory submissions yet._
