# autocrank-evals

Benchmark corpus, config-driven evaluation harness, and reproducible community leaderboard for [`autocrank`](https://github.com/ptem/autocrank).

`autocrank-evals` measures how accurately mathematical referee, statement fidelity, Stage 1 falsification, and proof-repair (`cook`) workflows catch genuine mathematical errors while keeping false positives low on valid theorems. Every non-smoke benchmark item carries primary-source mathematical provenance (arXiv v1/v2 diffs, published errata, Stacks Project / Kerodon / Mathlib commits, or peer-reviewed counterexamples) inside anonymized workspaces verified by SHA-256 locks.

## Corpus Overview

The locked public corpus (`manifest.lock.json`, 155 items) covers three canonical suites plus a config-driven extension layer:

| Suite | Eval Type(s) | Dev | Holdout | Focus |
| --- | --- | --- | --- | --- |
| `v1-core` | `card_referee`, `card_fidelity` | 16 (+3 smoke) | 48 (40 referee + 8 fidelity) | Classic proof errata, naive-check traps, subtle excerpt mismatches, and statement-drift fidelity |
| `v2-hard` (`v2.1`) | `card_referee` | 10 | 30 (20 buggy + 10 hard valid) | Research-level corrigenda, 2021 to 2026 computational counterexamples, and multi-card `deps` traps |
| `v3-triage-s1` | `triage_s1` | 10 (+2 smoke) | 36 (20 false + 16 sharp true) | Proof-free Stage 1 adversarial falsification with sandboxed `oracle.py` witness verification |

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
  --suite v3-triage-s1 \
  --split holdout \
  --k 3 \
  --driver claude-code \
  --model opus \
  --effort high \
  --eval-mode auto \
  --out runs/my-v3-holdout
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
