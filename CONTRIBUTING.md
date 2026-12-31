# Contributing to autocrank-evals

There are two ways to contribute: submitting reproducible evaluation results for any cloud or local model (Lane 1), and authoring new primary-source benchmarks or evaluation types (Lane 2).

## Lane 1: Submit Evaluation Results

Community results live in append-only directories under `submissions/<YYYY-MM-DD>-<slug>/`. Each submission contains three sanitized files:

- `meta.json`: run configuration, `autocrank` version, serving parameters, and run-time per-slice SHA-256 manifest attestation.
- `summary.json`: aggregated metrics (Wilson 95% CIs, wall-time medians/p95, token totals, tool hygiene, and per-item results).
- `results.jsonl.gz`: gzip-compressed canonical trial records (deduplicated, stripped of raw terminal dumps and host paths).

### Official vs. Exploratory Tiers

- **Official Holdout Leaderboard (`official`):** Requires a single canonical suite on `split = "holdout"`, `variant = "canonical"`, complete non-smoke coverage for that suite, **`k >= 3`** repeated trials per item, `>= 95%` `ok` trial rate (zero `precheck_blocked`), zero tool isolation breaches, sandboxing enabled, and a run-time `corpus_slice_sha256` + `suite_versions` matching `manifest.lock.json` (`autocrank >= v0.5.5`). Note: legacy alias `--suite v1-core` expands to two suites (`referee-l2` + `fidelity-l2`), so either run `--suite referee-l2` / `--suite fidelity-l2` directly or pass `--split-by-suite` to `package`.
- **Exploratory, Partial, and Ablation Runs (`exploratory`):** Valid runs at `k = 1` or `k = 2`, `dev` splits, `alpha_rename` contamination checks, filtered slices (`--difficulty`, `--scope`, `--origin`), or custom `eval_types` overrides are welcome and appear in a separate leaderboard section with their exact classification reasons. You can filter or re-aggregate by `k` later.

### Step 1: Run the Evaluation Locally

Make sure `autocrank --version` reports `v0.5.5` or newer and `bwrap` is installed (required for `eval=auto` sandboxing).

#### Option A: Subscription CLI (`claude-code`, `codex`, `gemini-cli`, `agy-cli`)

```bash
cargo run --release -- run \
  --corpus corpus/ \
  --autocrank-bin /path/to/autocrank \
  --suite falsify-l3 \
  --split holdout \
  --k 3 \
  --driver claude-code \
  --model opus \
  --effort high \
  --eval-mode auto \
  --jobs 2 \
  --out runs/falsify-l3-holdout-opus
```

#### Option B: Local Server (`llama-server`, `vLLM`, `Ollama`) via `matrix.toml`

Copy [matrices/local-starter.example.toml](matrices/local-starter.example.toml), edit the model ID, quantization, context length, and hardware fields, then run:

```bash
cargo run --release -- matrix my-local-matrix.toml \
  --autocrank-bin /path/to/autocrank \
  --out runs/my-local-matrix
```

Keyless loopback URLs (`http://127.0.0.1:...`, `http://localhost:...`, `http://[::1]:...`) run without billing flags. For a LAN or Tailscale local server, set `billing_exempt = true` on that target and pass `--allow-lan-exempt`.

#### Option C: OpenRouter or Cloud API via `matrix.toml`

Copy [matrices/openrouter-starter.example.toml](matrices/openrouter-starter.example.toml), export `OPENROUTER_API_KEY`, and opt in explicitly to metered API billing:

```bash
cargo run --release -- matrix my-openrouter.toml \
  --autocrank-bin /path/to/autocrank \
  --allow-api-billing \
  --out runs/my-openrouter
```

`autocrank-evals package` never copies `compiled_drivers.toml`, `base_url`, `cmd`, or API keys into `submissions/`.

### Step 2: Package and Verify Locally

Package either a single run directory or an entire `matrix` output root directly into `submissions/`:

```bash
cargo run --release -- package runs/falsify-l3-holdout-opus \ \
  --out-root submissions/ \
  --contributor your-github-handle \
  --engine llama.cpp \
  --quantization Q4_K_M \
  --context-length 32768 \
  --hardware "1x RTX 4090 24GB" \
  --notes "Optional single-line run note"
```

Useful packaging flags:

- `--out submissions/2026-12-31-<custom-slug>`: choose an explicit directory slug (`YYYY-MM-DD-<lowercase-slug>`).
- `--split-by-suite`: split a multi-suite run into one submission directory per suite.
- `--extra key=value` (repeatable): attach structured metadata into `meta.json` (`submission.extra`) when you want to record additional runner or serving fields.

`package` deduplicates `--resume` logs, strips `stderr_tail`/`stdout_tail`/`error`, scrubs host binary paths, writes `results.jsonl.gz`, and automatically runs `verify-submission`. You can run the deterministic CI verifier locally, or add `--verify-oracles` inside `nix develop` to also re-execute repo-tracked `oracle.py` witness checks inside `bwrap`:

```bash
# Deterministic CI verification:
cargo run --release -- verify-submission submissions/2026-12-31-<slug>
# Plus local sandboxed oracle.py re-verification:
cargo run --release -- verify-submission submissions/2026-12-31-<slug> --verify-oracles
```

### Step 3: Open a Pull Request on `eval/<slug>`

1. Create a branch named `eval/<slug>` (for example `eval/2026-12-31-falsify-l3-qwen3-alice`).
2. Add **only** your single new directory under `submissions/<YYYY-MM-DD>-<slug>/` (`meta.json`, `summary.json`, `results.jsonl.gz`). If you ran a multi-cell matrix, open one PR per submission folder (or submit one folder at a time) so each PR receives a clean single-submission CI scorecard.
3. **Do not edit `reports/leaderboard.md` manually.** A post-merge GitHub Actions workflow regenerates `reports/leaderboard.md` automatically after merge, eliminating merge conflicts between concurrent submission PRs.
4. Open a PR against `main` using the eval submission PR template.

### Verification and Trust Model

For every submission PR, `.github/workflows/verify-submission.yml`:

1. Confirms the diff strictly adds (`A`) the three allowed files under one brand-new `submissions/<YYYY-MM-DD>-<slug>/` directory with zero modifications outside it.
2. Builds `autocrank-evals` from the trusted `main` base commit (`base.sha`) so untrusted PR code never executes during verification.
3. Runs `verify-submission`, checking gzip decompression caps (5 MiB compressed / 50 MiB uncompressed), JSON-decoded PII/secret hygiene (across both string values and object keys), display-field Markdown safety, RFC 3339 `submitted_at` bounds, live `BenchmarkItem` metadata alignment across every trial, presence of `witness_verification` receipts on oracle-backed catches, deterministic `score_trial` + `summarize_results` replay against `summary.json`, `autocrank_version >= 0.5.5`, and `corpus_slice_sha256` against `manifest.lock.json`.
4. Publishes the verified scorecard and tier classification to the workflow Job Summary.

Local community submissions are **self-attested**: CI certifies locked holdout completeness, scoring consistency, recorded witness receipts, and artifact hygiene, not remote model execution. Maintainers running `.github/workflows/leaderboard.yml` on GitHub should enable **Settings > Actions > General > Allow GitHub Actions to create and approve pull requests** (and optionally configure a `LEADERBOARD_BOT_TOKEN` secret if branch protection requires status checks on automated leaderboard PRs).

---

## Lane 2: Author New Benchmarks or Evaluation Types

Before adding benchmark items, read [AGENTS.md](AGENTS.md) and [suites/README.md](suites/README.md). Every benchmark PR must satisfy these rules:

1. **Holdout integrity:** Never inspect `split = "holdout"` failures to tune prompts and then report gains on that same holdout.
2. **Primary-source provenance only:** Record the real arXiv diff, erratum, Stacks/Kerodon/Mathlib commit, or published counterexample in `item.toml` or `suites/*.toml`. Never add synthetic LLM-invented toy bugs to `holdout`. Real organic failures captured from actual `cook` or research runs (`origin = "llm_natural_failure"`, `provenance.kind = "llm_transcript"`) require human verification, `provenance.generator_family` outside `workspace/`, and dedicated suites or `by_generator_family` stratification.
3. **Required taxonomy and holdout versioning:** Every non-smoke item must set objective `difficulty` (`L1` through `L5`), `scope`, and `origin` (never derived from peeking at holdout model failures). Suite versions (`MAJOR.MINOR` in `suites/catalog.toml`) track frozen `holdout` changes only; adding or editing `dev` or `smoke` items never bumps a suite's version.
3. **Anonymized workspaces:** Keep author names, paper titles, arXiv IDs, DOIs, and revealing slugs out of materialized workspace files.
4. **Real receipts only:** Never hand-forge `.evidence/` receipts; generate receipts via `autocrank run-check` in a clean throwaway workspace.
5. **No deterministic giveaways:** Keep `[SUSPECT]` tags, convention-conflict banners, and broken `\ref{?}`/`\cite{?}` blockers in `autocrank`'s unit tests rather than LLM benchmarks.
6. **Declarative first:** Prefer adding new benchmarks as `suites/*.toml` and `eval_types/*.toml` specs before extending Rust code.
7. **Validate and lock:** Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo run -- validate corpus/ --autocrank-bin /path/to/autocrank --write-manifest` so `manifest.lock.json` locks new non-private items without altering existing item hashes.
