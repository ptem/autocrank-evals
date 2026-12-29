# Declarative Evaluation Suites (`suites/*.toml`)

Add new benchmark items purely in TOML without editing Rust code.

## Creating a new suite

Place a `.toml` file under `suites/` (or any directory passed via `--suites-dir`) with:

- Top-level `schema_version = 1`, `suite = "<name>"`, `eval_type = "<id>"`, and `split = "dev" | "holdout" | "private"`.
- Optional `[defaults]` (`vintage`, `domain`, `subtype`, `difficulty`, `guardrail`, `forbidden_terms`, `verification_mode`).
- One or more `[[items]]` entries defining `id`, `role` (`buggy`, `control`, `expected_abstain`, `exact_target`, `cook_repair`, `cook_trap`), workspace content via `[items.card]` or `[items.files]`, `[items.provenance]`, and `[items.ground_truth]`.

## Creating a new evaluation type

Add `eval_types/<id>.toml` and pass `--eval-types-dir <dir>` to define custom `[materialize]`, `[invoke]`, and `[scoring]` rules (`binary_verdict`, `exact_verdict`, `abstain_calibration`, `cook_outcome`, `json_assertions`, or sandboxed `external_scorer`).

## Running multi-model grids

Define targets, slices, and paired comparisons in a `matrix.toml` file and execute:

```bash
autocrank-evals matrix path/to/matrix.toml --out runs/my-matrix
```
