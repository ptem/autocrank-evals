# Declarative Evaluation Suites (`suites/`) and Taxonomy Guide

`suites/catalog.toml` defines canonical repository suites, holdout `MAJOR.MINOR` versions, allowed `eval_types`, and legacy `--suite` aliases (`v1-core`, `v2-hard`, `v3-triage-s1`). New benchmark packs can be authored purely in TOML under `suites/<name>.toml` (or an out-of-repo `--suites-dir`) without editing Rust code.

## Canonical Suite Naming and Versioning

Use `<family>-l<N>` for canonical suites (for example `referee-l2`, `referee-l3`, `referee-l4`, `fidelity-l2`, `falsify-l3`, `cook-l3`, `manuscript-l4`, or `referee-llm-l4` for organic LLM failure suites) with semantic holdout versions:

- **`version` (`MAJOR.MINOR`) tracks frozen `holdout` changes only.** Adding or fixing `dev` or `smoke` items never bumps `version`, keeping merged `holdout` submissions valid.
- **Minor bump (`1.0` to `1.1`):** Holdout fixture hygiene fix (same item count and ground-truth contract; prior runs demote to Exploratory once `manifest.lock.json` updates so pre-fix and post-fix holdout scores stay cleanly separated).
- **Major bump (`1.x` to `2.0`):** Adding or retiring holdout items, changing ground-truth labels, or changing `eval_types/*.toml` scoring contracts.

## Item Taxonomy (`difficulty`, `scope`, `origin`)

Every non-smoke item must declare three objective fields (never assigned by peeking at holdout model failures):

- **`difficulty` (`L1` through `L5`):**
  - `L1` (Foundational): Short (`<= 15` lines), single-card elementary proof error or small direct counterexample (smoke fixtures and small-model sanity floor).
  - `L2` (Standard): Short single-card classic errata, subtle fidelity drift, excerpt mismatches, or naive-check traps (`15` to `35` lines).
  - `L3` (Research): Research-level corrigenda, 2 to 3 card `deps` traps, `30` to `60` line proof gaps, or computational falsification needing CAS/search.
  - `L4` (Deep / Convoluted): Long proofs (`60` to `150` lines) with buried or non-local flaws, cross-section manuscript seam drift, hard `cook` repairs/traps, or tough falsifications.
  - `L5` (Frontier): Multi-page / multi-file research proofs (`150+` lines or 4+ interacting lemmas/sections) or hard adversarial bluffs.
- **`scope`:** `single_card` | `multi_card` | `long_proof` | `manuscript` | `cook_loop`.
- **`origin`:** `human_erratum` | `statement_revision` | `computational_counterexample` | `llm_natural_failure` (requires `provenance.kind = "llm_transcript"` or `"workspace_private"`, `provenance.generator_family`, `source_ref`, and `verified_by`, with automatic workspace vendor-name anonymization linting) | `valid_control` | `smoke`.

## Creating a New Declarative Suite

Place a `.toml` file under `suites/` (and register its canonical ID in `suites/catalog.toml`, or pass an out-of-repo `--suites-dir` with inline `version = "1.0"`):

- Top-level `schema_version = 1`, `suite = "<family>-l<N>"`, optional `version = "1.0"`, `eval_type = "<id>"`, and `split = "dev" | "holdout" | "private"`.
- Optional `[defaults]` (`difficulty`, `scope`, `origin`, `vintage`, `domain`, `subtype`, `guardrail`, `forbidden_terms`, `verification_mode`).
- One or more `[[items]]` entries defining `id`, `role` (`buggy`, `control`, `expected_abstain`, `exact_target`, `cook_repair`, `cook_trap`), workspace content via `[items.card]` or `[items.files]`, `[items.provenance]`, and `[items.ground_truth]`.

## Running Filtered Slices and Multi-Model Grids

Filter runs by suite (canonical ID or legacy alias), difficulty, scope, or origin:

```bash
autocrank-evals run --suite referee-l3 --split holdout --k 3 ...
autocrank-evals run --difficulty L3 --scope multi_card --split holdout ...
autocrank-evals matrix matrices/local-starter.example.toml --autocrank-bin /path/to/autocrank --out runs/my-matrix
```
