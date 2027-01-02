# Contributing to autocrank-evals

You can contribute in two ways: submitting reproducible evaluation runs for cloud or local models (Lane 1), or authoring new primary-source benchmarks and eval types (Lane 2).

## Lane 1: Submit evaluation results

Community results are stored in append-only directories grouped by suite under `submissions/<suite>/<YYYY-MM-DD>-<slug>/` (or `submissions/multi/...` for unsplit multi-suite exploratory runs). Each directory holds three sanitized files: `meta.json` (run settings, `autocrank` version, serving metadata, and run-time per-slice SHA-256 hashes), `summary.json` (Wilson 95% intervals, wall-time medians and p95, token totals, tool hygiene, and per-item scores), and `results.jsonl.gz` (deduplicated canonical trial records with raw terminal dumps and host paths stripped).

### Official vs. exploratory tiers

Runs qualify for the **Official Holdout Leaderboard (`official`)** when they cover one complete canonical suite on `split = "holdout"` and `variant = "canonical"`, run at least `k >= 3` repeated trials per item with `>= 95%` `ok` trials (zero `precheck_blocked`), record zero tool isolation breaches, keep OS sandboxing enabled (`bwrap` on Linux or Seatbelt on macOS), use `autocrank >= v0.5.5`, and match `manifest.lock.json` on both `corpus_slice_sha256` and `suite_versions`. Because the legacy alias `--suite v1-core` expands to two suites (`referee-l2` and `fidelity-l2`), either run those suites separately or pass `--split-by-suite` to `package`.

Valid runs that do not meet every official requirement (`k = 1` or `k = 2`, `dev` splits, `alpha_rename` contamination runs, `--allow-no-sandbox` runs, filtered slices via `--difficulty`/`--scope`/`--origin`, or custom `eval_types` overrides) are still welcome. They appear in the **Exploratory** section of the leaderboard alongside the exact reasons for their tier, and can be filtered or re-aggregated by `k` later.

### Step 1: Run the evaluation locally

Confirm `autocrank --version` reports `0.5.5` or newer (prebuilt binaries are on the [autocrank releases page](https://github.com/ptem/autocrank/releases)). Once `autocrank` is on `PATH`, you can omit `--autocrank-bin` (or pass `--autocrank-bin /path/to/autocrank` to test a custom build). Sandboxed `eval=auto` and `oracle.py` verification use `bwrap` (`bubblewrap`) on Linux and built-in Seatbelt (`sandbox-exec`) on macOS. If you run inside a nested sandbox or an unsupported OS, pass `--allow-no-sandbox` (which classifies the run as Exploratory).

#### Subscription CLI (`claude-code`, `codex`, `gemini-cli`, `agy-cli`)

```bash
cargo run --release -- run \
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

#### Local server (`llama-server`, `vLLM`, `Ollama`) via `matrix.toml`

Copy [matrices/local-starter.example.toml](matrices/local-starter.example.toml), fill in your model ID, quantization, context length, and hardware, then run:

```bash
cargo run --release -- matrix my-local-matrix.toml \
  --out runs/my-local-matrix
```

The starter matrix defaults to the compact `referee-l1` and `falsify-l2` floor suites (18 holdout items each) so local sweeps finish quickly, with harder suites commented below. Keyless loopback URLs (`http://127.0.0.1:...`, `http://localhost:...`, `http://[::1]:...`) run without billing flags. For a LAN or Tailscale machine you own, set `billing_exempt = true` on that target and pass `--allow-lan-exempt`.

#### OpenRouter or cloud API via `matrix.toml`

Copy [matrices/openrouter-starter.example.toml](matrices/openrouter-starter.example.toml), export `OPENROUTER_API_KEY`, and opt in explicitly to metered billing:

```bash
cargo run --release -- matrix my-openrouter.toml \
  --allow-api-billing \
  --out runs/my-openrouter
```

`autocrank-evals package` never copies `compiled_drivers.toml`, `base_url`, `cmd`, or API keys into `submissions/`.

### Step 2: Package and verify locally

Package a single run directory or an entire `matrix` output root directly into `submissions/`:

```bash
cargo run --release -- package runs/my-local-matrix \
  --out-root submissions/ \
  --contributor your-github-handle
```

If you ran `run` directly instead of `matrix` (where serving fields come from `matrix.toml`), attach serving metadata with `--engine`, `--quantization`, `--context-length`, `--hardware`, and `--notes`. You can also pass `--out submissions/<suite>/2026-12-31-<custom-slug>` to choose the folder name directly, `--split-by-suite` to split a multi-suite run into one bundle per suite, or repeatable `--extra key=value` flags to record extra metadata under `meta.json` (`submission.extra`).

`package` deduplicates `--resume` logs, strips `stderr_tail`/`stdout_tail`/`error`, scrubs host paths, writes `results.jsonl.gz`, and runs `verify-submission` automatically. You can re-run the deterministic verifier on its own, or add `--verify-oracles` inside `nix develop` (or any Linux/macOS environment with math Python packages) to re-execute repo-tracked `oracle.py` witness checks inside the OS sandbox:

```bash
# Deterministic CI verification:
cargo run --release -- verify-submission submissions/<suite>/2026-12-31-<slug>
# Plus local sandboxed oracle.py re-verification:
cargo run --release -- verify-submission submissions/<suite>/2026-12-31-<slug> --verify-oracles
```

### Step 3: Open a pull request on `eval/<slug>`

1. Create a branch named `eval/<slug>` (for example `eval/2026-12-31-qwen3-alice`).
2. Commit only your new `submissions/<suite>/<YYYY-MM-DD>-<slug>/` directory (or directories, up to 25 per PR when submitting cells from a matrix), each containing `meta.json`, `summary.json`, and `results.jsonl.gz`.
3. Do not edit `reports/leaderboard.md` by hand. A post-merge GitHub Actions workflow regenerates it automatically after merge so concurrent PRs do not conflict.
4. Open a PR against `main` using the eval submission template.

### How CI verifies submissions

On every submission PR, `.github/workflows/verify-submission.yml` checks that the diff strictly adds (`A`) the three allowed files under one or more brand-new `submissions/<suite>/<YYYY-MM-DD>-<slug>/` directories with zero changes elsewhere. It builds `autocrank-evals` from the trusted `main` base commit (`base.sha`) so PR code never runs during verification, then runs `verify-submission` on every added directory. That checks gzip size caps (5 MiB compressed, 50 MiB uncompressed), JSON-decoded PII and secret hygiene across both values and keys, display-field Markdown safety, RFC 3339 `submitted_at` bounds, live item-metadata alignment on every trial, `witness_verification` receipts on oracle-backed catches, deterministic `score_trial` and `summarize_results` replay against `summary.json`, `autocrank_version >= 0.5.5`, and `corpus_slice_sha256` against `manifest.lock.json`, before posting the verified scorecards to the workflow Job Summary.

Community submissions are self-attested: CI certifies locked holdout completeness, scoring consistency, recorded witness receipts, and bundle hygiene, not remote model execution. Maintainers hosting `.github/workflows/leaderboard.yml` on GitHub need **Settings > Actions > General > Allow GitHub Actions to create and approve pull requests** enabled (and optionally a `LEADERBOARD_BOT_TOKEN` secret if branch protection requires status checks on automated leaderboard PRs).

---

## Lane 2: Author new benchmarks or eval types

Read [suites/README.md](suites/README.md) before authoring new items or suites. Every benchmark PR has to follow these rules:

1. **Holdout integrity:** Never inspect `split = "holdout"` failures to tune prompts and then report gains on that same holdout. Iterate strictly on `split = "dev"`.
2. **Primary-source provenance only:** Record the real arXiv diff, erratum, Stacks/Kerodon/Mathlib commit, or published counterexample in `item.toml` or `suites/*.toml`. Do not add synthetic LLM-invented toy bugs to `holdout`. Organic failures captured from real `cook` or research runs (`origin = "llm_natural_failure"`, `provenance.kind = "llm_transcript"`) require human verification, `provenance.generator_family` outside `workspace/`, and dedicated suites or `by_generator_family` stratification so human-errata metrics stay unconfounded.
3. **Objective taxonomy and holdout versioning:** Every non-smoke item must set `difficulty` (`L1` through `L5`), `scope`, and `origin` based on structure rather than holdout failure rates. Suite versions (`MAJOR.MINOR` in `suites/catalog.toml`) track frozen `holdout` changes only; adding or fixing `dev` or `smoke` items never bumps a suite version.
4. **Anonymized workspaces:** Keep author names, paper titles, arXiv IDs, DOIs, vendor/model names, and revealing slugs out of materialized `workspace/` and `variant_alpha_rename/` files. `autocrank-evals validate` enforces an anonymization lint.
5. **Real receipts only:** Never hand-forge `.evidence/` files. Materialize check receipts via `autocrank run-check` in a clean throwaway git workspace, and leave fixture `library/excerpts/` at `status = "draft"` unless backed by a real verified receipt.
6. **No deterministic giveaways:** Keep `[SUSPECT]` tags, `Convention conflicts` banners, and broken `\ref{?}`/`\cite{?}` precheck blockers in `autocrank`'s unit tests rather than LLM benchmark items.
7. **Declarative first:** Prefer adding new benchmarks as `suites/*.toml` and `eval_types/*.toml` specs before extending Rust code.
8. **Validate and lock:** Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo run -- validate corpus/ --autocrank-bin /path/to/autocrank --write-manifest` so `manifest.lock.json` locks new non-private items without altering existing item hashes.
