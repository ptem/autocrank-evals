# Declarative suites (`suites/`) and taxonomy guide

[catalog.toml](catalog.toml) registers canonical repository suites, holdout `MAJOR.MINOR` versions, allowed `eval_types`, and legacy `--suite` aliases (`v1-core`, `v2-hard`, `v3-triage-s1`). You can author new benchmark packs purely in TOML under `suites/<name>.toml` (or an out-of-repo `--suites-dir`) without touching Rust code.

## Suite naming and holdout versioning

Canonical suites follow `<family>-l<N>` (such as `referee-l1`, `referee-l4`, `fidelity-l3`, `falsify-l2`, `cook-l3`, `manuscript-l3`, `abstain-l4`, or `referee-llm-l4` for organic LLM failure suites) with semantic `MAJOR.MINOR` holdout versions.

The version field tracks frozen `holdout` changes only, so adding or editing `dev` or `smoke` items never invalidates merged `holdout` submissions. A minor bump (`1.0` to `1.1`) marks a holdout fixture hygiene fix with the same item count and capability target (older holdout runs automatically demote to Exploratory once `manifest.lock.json` updates so pre-fix and post-fix scores are never silently pooled). A major bump (`1.x` to `2.0`) marks adding or retiring holdout items, changing ground-truth labels, or changing `eval_types/*.toml` scoring contracts.

## Item taxonomy (`difficulty`, `scope`, `origin`)

Every non-smoke item sets three objective fields based on structure and source provenance rather than holdout failure rates:

- `difficulty` (`L1` through `L5`):
  - `L1` (Foundational): Short single-card proof errors (10 to 25 lines, zero upstream dependencies) or small direct counterexamples meant as a local-model sanity floor.
  - `L2` (Standard): Single-card classic errata, subtle fidelity drift, excerpt mismatches, naive-check traps, or compact proof-free falsification.
  - `L3` (Research): Research corrigenda, 2-to-3 card `deps` traps, 30-to-60 line proof gaps, bounded `cook` loops, manuscript slot/seam audits, or computational falsification needing CAS or search.
  - `L4` (Deep): Anchor-gated long proofs (40 to 120 lines), 3-to-4 card transitive dependency graphs, truncation-calibration traps, or threshold-dimension falsifications.
  - `L5` (Frontier): 150-line proofs or 5-to-6 card multi-hop dependency DAGs with inherited definitions and conventions.
- `scope`: `single_card` | `multi_card` | `long_proof` | `manuscript` | `cook_loop`.
- `origin`: `human_erratum` | `statement_revision` | `computational_counterexample` | `llm_natural_failure` (requires `provenance.kind = "llm_transcript"` or `"workspace_private"`, `provenance.generator_family`, `source_ref`, and `verified_by`, with workspace vendor-name anonymization linting) | `valid_control` | `smoke`.

## Authoring a TOML-only suite

Place a `.toml` file under `suites/` (and register its canonical ID in `suites/catalog.toml`, or pass an out-of-repo `--suites-dir` with inline `version = "1.0"`). A suite file defines top-level `schema_version = 1`, `suite = "<family>-l<N>"`, optional `version = "1.0"`, `eval_type = "<id>"`, and `split = "dev" | "holdout" | "private"`, an optional `[defaults]` table (`difficulty`, `scope`, `origin`, `vintage`, `domain`, `subtype`, `guardrail`, `forbidden_terms`, `verification_mode`), and one or more `[[items]]` entries setting `id`, `role` (`buggy`, `control`, `expected_abstain`, `exact_target`, `cook_repair`, `cook_trap`), workspace content via `[items.card]` or `[items.files]`, `[items.provenance]`, and `[items.ground_truth]`.

## Running filtered slices

You can filter runs by suite (canonical ID or legacy alias), difficulty, scope, or origin:

```bash
autocrank-evals run --suite referee-l4 --split holdout --k 3 ...
autocrank-evals run --difficulty L3 --scope multi_card --split holdout ...
autocrank-evals matrix matrices/local-starter.example.toml --autocrank-bin /path/to/autocrank --out runs/my-matrix
```
