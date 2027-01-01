# autocrank-evals

Benchmark corpus, config-driven evaluation harness, and reproducible community leaderboard for [`autocrank`](https://github.com/ptem/autocrank).

`autocrank-evals` measures how accurately mathematical referee, statement fidelity, manuscript slot/seam audit, Stage 1 falsification, and proof-repair (`cook`) workflows catch genuine mathematical errors while keeping false positives low on valid theorems. Every non-smoke benchmark item carries primary-source mathematical provenance (arXiv v1/v2 diffs, published errata, Stacks Project / Kerodon / Mathlib commits, or peer-reviewed counterexamples) inside anonymized workspaces verified by SHA-256 locks.

## Corpus Overview

The locked public corpus (`manifest.lock.json`, 495 items) uses a 3-axis taxonomy declared in [suites/catalog.toml](suites/catalog.toml): canonical `<family>-l<N>` suites with semantic `MAJOR.MINOR` holdout versions, objective item difficulty (`L1` through `L5`), structural `scope` (`single_card`, `multi_card`, `long_proof`, `manuscript`, `cook_loop`), and mistake `origin` (`human_erratum`, `statement_revision`, `computational_counterexample`, `llm_natural_failure`, `valid_control`). Legacy suite names (`v1-core`, `v2-hard`, `v3-triage-s1`) still work as `--suite` and `matrix.toml` filter aliases.

| Suite | Holdout Version | Eval Type | Difficulty | Dev | Holdout | Focus |
| --- | --- | --- | --- | --- | --- | --- |
| `referee-l1` | `1.0` | `card_referee_anchored` | `L1` | 6 (3 buggy + 3 valid) | 18 (9 buggy + 9 valid) | Compact local-model floor: anchor-gated single-card proof audits (17 to 20 lines, zero deps), balanced checks, 3 minimal-pair twins, a true-statement/broken-proof trap, and 4 `alpha_rename` probes |
| `referee-l2` | `1.1` | `card_referee` | `L2` (band `L1`–`L3`) | 12 (+2 smoke) | 40 (20 buggy + 20 valid) | Core proof errata, naive-check traps, and subtle excerpt mismatches (legacy `v1-core`) |
| `fidelity-l2` | `1.0` | `card_fidelity` | `L2` | 4 (+1 smoke) | 8 | Statement equivalence, added-hypothesis traps, and convention drift (legacy `v1-core`) |
| `fidelity-l3` | `1.0` | `card_fidelity` | `L3` | 10 (2 per verdict) | 30 (6 per verdict) | Research-level 5-way statement fidelity across git-ref and against-excerpt modes: hidden redundancies, dual-shift DEF cancellations, byte-identical convention/DEF drifts, trade-offs, truncation baits, charity-stable abstentions, and 10 `alpha_rename` probes |
| `referee-l3` | `1.1` | `card_referee` | `L3` | 10 | 30 (20 buggy + 10 hard valid) | Research corrigenda, 2021 to 2026 computational counterexamples, and multi-card `deps` traps (legacy `v2-hard`) |
| `referee-l4` | `1.0` | `card_referee_anchored` | `L4` | 14 (8 buggy + 6 valid) | 36 (20 buggy + 16 valid) | Anchor-gated long-proof (40 to 76 lines) and 3-to-4 card transitive-dep errata, 7 minimal-pair twins, and 12 `alpha_rename` probes |
| `referee-l5` | `1.0` | `card_referee_anchored` | `L5` | 8 (4 buggy + 4 valid) | 24 (12 buggy + 12 valid) | Frontier anchor-gated 150-line long proofs (zero truncation, `<= 24,000 B` quote-repair budget) and 5-to-6 card transitive DAGs with 2-hop inherited definitions, `conventions.toml`, balanced checks, 5 minimal-pair twins, and 8 `alpha_rename` probes |
| `falsify-l2` | `1.0` | `triage_s1` | `L2` | 6 (3 false + 3 true) | 18 (9 false + 9 sharp true) | Compact local-model floor: proof-free single-card falsification with deterministic sandboxed `oracle.py --verify-witness` verifiers on every false item, balanced `falsification` checks, and 4 `alpha_rename` probes |
| `falsify-l3` | `1.0` | `triage_s1` | `L3` | 10 (+2 smoke) | 36 (20 false + 16 sharp true) | Proof-free Stage 1 adversarial falsification with sandboxed `oracle.py` witness verification (legacy `v3-triage-s1`) |
| `falsify-l4` | `1.0` | `triage_s1` | `L4` | 12 (7 false + 5 true) | 36 (20 false + 16 sharp true) | Frontier-hard proof-free falsification targeting threshold-dimension and guided-search counterexamples (`14/20` holdout false from 2025 to 2026 arXiv) against knife-edge sharp true controls, balanced `falsification` checks, and 12 `alpha_rename` probes |
| `cook-l3` | `1.0` | `cook_l3` | `L3` | 8 (+2 smoke) | 24 (12 repair + 12 trap) | Bounded unattended `cook` proof-repair and false-claim trap loop with fail-closed drift, tampering, and check-crash guards |
| `manuscript-l3` | `1.0` | `slot_fidelity`, `slot_proof`, `seam_audit` | `L3` | 13 (+3 smoke) | 36 (12 per surface) | Blind manuscript slot statement fidelity, `[PROOF:L]` anchor-gated slot proof adaptation, and multi-section whole-manuscript seam audits |
| `abstain-l4` | `1.0` | `card_referee_anchored` | `L4` | 9 (3 abstain + 3 buggy + 3 valid) | 27 (9 abstain + 9 buggy + 9 valid) | Epistemic calibration across `> 32 KiB` excerpts, BFS 0-byte omissions, and `> 20 KiB` checks paired against truncation-excuse buggy twins and anti-over-abstention controls |

See [reports/leaderboard.md](reports/leaderboard.md) for community `v0.5.5+` submissions.

## Quick Start

### 1. Environment

Enter the Nix devShell (Rust toolchain, Python 3 with `sympy`/`numpy`/`scipy`/`mpmath`, and `bubblewrap`):

```bash
nix develop
# Or for PARI/GP, SageMath, and Lean 4 checks:
nix develop .#full
```

Without Nix, install Rust (`>= 1.88`), Python 3 (`sympy`, `numpy`, `scipy`, `mpmath`), `bubblewrap` (`bwrap`), and a compiled `autocrank` binary (`>= v0.5.5`).

### 2. Validate the Corpus

```bash
cargo run -- validate corpus/ \
  --autocrank-bin /path/to/autocrank \
  --check-manifest
```

### 3. Run an Evaluation Sweep

Run a single model directly:

```bash
cargo run -- run \
  --corpus corpus/ \
  --autocrank-bin /path/to/autocrank \
  --suite falsify-l3 \
  --split holdout \
  --k 3 \
  --driver claude-code \
  --model opus \
  --effort high \
  --eval-mode auto \
  --out runs/my-falsify-l3-holdout
```

Or run a multi-model matrix against local OpenAI-compatible servers (`llama-server`, `vLLM`, `Ollama`) or OpenRouter using `matrices/`:

```bash
cargo run -- matrix matrices/local-starter.example.toml \
  --autocrank-bin /path/to/autocrank \
  --out runs/local-starter
```

### 4. Compare Two Runs or Submissions

```bash
cargo run -- compare runs/baseline runs/candidate
# Works identically on merged community submissions:
cargo run -- compare submissions/<run-a> submissions/<run-b>
```

`compare` computes exact Wilson 95% confidence intervals, item-level paired bootstrap 95% CIs (`B = 10,000`), and exact two-sided McNemar p-values stratified by item role.

## Contributing Results or New Benchmarks

- **Submit model evaluation results:** Follow [CONTRIBUTING.md](CONTRIBUTING.md) to run a sweep locally, package a sanitized append-only bundle with `autocrank-evals package`, and open a PR from an `eval/<slug>` branch.
- **Author new eval types or suites:** Add declarative TOML specs under `eval_types/` and `suites/` (see [suites/README.md](suites/README.md) and [AGENTS.md](AGENTS.md)).
