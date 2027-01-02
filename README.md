# autocrank-evals

Benchmark corpus and evaluation runner for [`autocrank`](https://github.com/ptem/autocrank).

`autocrank-evals` checks whether mathematical referee, statement fidelity, falsification, manuscript audit, and proof-repair (`cook`) runs actually catch real mathematical errors without flagging valid proofs. It is meant to keep prompts, tooling, and model comparisons honest across both cloud drivers and local OpenAI-compatible servers.

## What is in the corpus

Every non-smoke benchmark item comes from a primary mathematical source (arXiv v1/v2 diffs, published errata and corrigenda, Stacks Project, Kerodon, or Mathlib commits, or peer-reviewed counterexamples) rather than synthetic toy mistakes. Author names, paper titles, arXiv IDs, DOIs, and giveaway slugs stay in `item.toml` outside the materialized workspace, and `autocrank-evals validate` checks both anonymization and workspace integrity.

Items are split into `dev` (for iterating on prompts and tooling) and `holdout` (kept untouched for baselines and model comparisons), with SHA-256 digests frozen in [manifest.lock.json](manifest.lock.json). The public corpus currently holds 495 items (132 `dev` including 10 smoke fixtures, and 363 `holdout`) across 13 suites declared in [suites/catalog.toml](suites/catalog.toml). Each suite carries a semantic `MAJOR.MINOR` holdout version, and every non-smoke item records an objective difficulty (`L1` through `L5`), a structural `scope` (`single_card`, `multi_card`, `long_proof`, `manuscript`, `cook_loop`), and an `origin` (`human_erratum`, `statement_revision`, `computational_counterexample`, `llm_natural_failure`, `valid_control`). Legacy suite names (`v1-core`, `v2-hard`, `v3-triage-s1`) still work as `--suite` and `matrix.toml` aliases.

| Suite | Holdout version | Eval type | Level | Dev | Holdout | What it tests |
| --- | --- | --- | --- | --- | --- | --- |
| `referee-l1` | `1.1` | `card_referee_anchored` | `L1` | 6 | 18 (9 buggy, 9 valid) | Compact local-model floor: single-card anchor-gated proof audits (17 to 20 lines, zero deps), balanced checks, 3 minimal-pair twins, a true-statement/broken-proof trap, and 4 `alpha_rename` probes |
| `referee-l2` | `1.1` | `card_referee` | `L2` (`L1` to `L3`) | 12 (+2 smoke) | 40 (20 buggy, 20 valid) | Core proof errata, naive-check traps, and subtle excerpt mismatches (alias `v1-core`) |
| `referee-l3` | `1.1` | `card_referee` | `L3` | 10 | 30 (20 buggy, 10 valid) | Research corrigenda, 2021 to 2026 computational counterexamples, and multi-card `deps` traps (alias `v2-hard`) |
| `referee-l4` | `1.2` | `card_referee_anchored` | `L4` | 14 | 36 (20 buggy, 16 valid) | Anchor-gated long proofs (40 to 76 lines) and 3-to-4 card transitive `deps` errata, 7 minimal-pair twins, and 12 `alpha_rename` probes |
| `referee-l5` | `1.0` | `card_referee_anchored` | `L5` | 8 | 24 (12 buggy, 12 valid) | Anchor-gated 150-line long proofs and 5-to-6 card transitive DAGs with 2-hop inherited definitions, `conventions.toml`, balanced checks, 5 minimal-pair twins, and 8 `alpha_rename` probes |
| `fidelity-l2` | `1.0` | `card_fidelity` | `L2` | 4 (+1 smoke) | 8 | Statement equivalence, added-hypothesis traps, and convention drift (alias `v1-core`) |
| `fidelity-l3` | `1.0` | `card_fidelity` | `L3` | 10 | 30 (6 per verdict) | Research-level 5-way statement fidelity across git-ref and against-excerpt modes: hidden redundancies, dual-shift definition cancellations, byte-identical convention drifts, trade-offs, truncation baits, abstentions, and 10 `alpha_rename` probes |
| `falsify-l2` | `1.1` | `triage_s1` | `L2` | 6 | 18 (9 false, 9 true) | Compact local-model floor: proof-free single-card falsification with sandboxed `oracle.py --verify-witness` verifiers on every false item, balanced checks, and 4 `alpha_rename` probes |
| `falsify-l3` | `1.0` | `triage_s1` | `L3` | 10 (+2 smoke) | 36 (20 false, 16 true) | Proof-free Stage 1 falsification with sandboxed `oracle.py` witness verification against sharp true controls (alias `v3-triage-s1`) |
| `falsify-l4` | `1.0` | `triage_s1` | `L4` | 12 | 36 (20 false, 16 true) | Harder proof-free falsification targeting threshold-dimension and guided-search counterexamples (`14/20` holdout false from 2025 to 2026 arXiv) against knife-edge sharp controls and 12 `alpha_rename` probes |
| `cook-l3` | `1.0` | `cook_l3` | `L3` | 8 (+2 smoke) | 24 (12 repair, 12 trap) | Bounded unattended `cook` proof-repair and false-claim trap loop with drift, tampering, and check-crash guards |
| `manuscript-l3` | `1.0` | `slot_fidelity`, `slot_proof`, `seam_audit` | `L3` | 13 (+3 smoke) | 36 (12 per surface) | Blind manuscript slot statement fidelity, anchor-gated slot proof adaptation, and multi-section seam audits |
| `abstain-l4` | `1.0` | `card_referee_anchored` | `L4` | 9 | 27 (9 abstain, 9 buggy, 9 valid) | Calibration under truncation across `> 32 KiB` excerpts, BFS omissions, and `> 20 KiB` checks paired against truncation-excuse buggy twins and valid controls |

Community `v0.5.5+` results are collected in [reports/leaderboard.md](reports/leaderboard.md).

## Quick start

### Environment

You need an `autocrank` binary (`v0.5.5` or newer), Rust (`1.88+`), and Python 3 with `sympy`, `numpy`, `scipy`, and `mpmath`. Prebuilt `autocrank` binaries for Linux and macOS are on the [autocrank releases page](https://github.com/ptem/autocrank/releases), or you can install one directly with:

```bash
curl -fsSL https://raw.githubusercontent.com/ptem/autocrank/main/install.sh | sh
```

If you use Nix, the repo shell brings in Rust, the math Python packages, and Linux `bubblewrap` (`bwrap`):

```bash
nix develop
# Adds PARI/GP, SageMath, and Lean 4 for extended check scripts:
nix develop .#full
```

Sandboxed `autocrank-eval` execution and `oracle.py` witness verification use `bwrap` (`bubblewrap`) on Linux and built-in Seatbelt (`sandbox-exec`) on macOS, so both platforms support Official Holdout runs out of the box. Passing `--allow-no-sandbox` skips sandboxing (for example inside nested containers) and classifies the run as Exploratory.

### Validate the corpus

`validate`, `run`, and `matrix` use `autocrank` from `PATH` automatically (pass `--autocrank-bin /path/to/autocrank` to pin a custom build):

```bash
cargo run -- validate corpus/ --check-manifest
```

### Run an evaluation sweep

To test a single model against one suite:

```bash
cargo run --release -- run \
  --suite referee-l1 \
  --split holdout \
  --k 3 \
  --driver claude-code \
  --model opus \
  --effort high \
  --eval-mode auto \
  --out runs/referee-l1-holdout-opus
```

For local OpenAI-compatible servers (`llama-server`, `vLLM`, `Ollama`) or OpenRouter, copy one of the starter configs in `matrices/` and run a matrix:

```bash
cargo run --release -- matrix matrices/local-starter.example.toml \
  --out runs/local-starter
```

### Compare two runs or submissions

```bash
cargo run --release -- compare runs/baseline runs/candidate
# Also works directly on merged community bundles:
cargo run --release -- compare submissions/<suite>/<run-a> submissions/<suite>/<run-b>
```

`compare` reports exact Wilson 95% confidence intervals, item-level paired bootstrap 95% intervals (`B = 10,000`), and exact two-sided McNemar p-values broken down by item role.

## Contributing

To submit evaluation results for any cloud or local model, or to author new suites and eval types, see [CONTRIBUTING.md](CONTRIBUTING.md) and [suites/README.md](suites/README.md).

## License

Licensed under the [Mozilla Public License 2.0](./LICENSE).
