## Evaluation Submission Summary

- **Submission folder(s):** `submissions/<suite>/YYYY-MM-DD-<slug>/`
- **Branch name:** `eval/<slug>`
- **Suite(s) / Split / `k`:** (e.g. `referee-l1@1.0`, `falsify-l2@1.0` / `holdout` / `k = 3`)
- **Model & Driver:** (e.g. `Qwen3-32B` via `local-llama`, `eval = auto`, `effort = high`)
- **Serving & Hardware:** (e.g. `llama.cpp`, `Q4_K_M`, `32768` ctx, `1x RTX 4090 24GB`)
- **`autocrank --version`:** (must be `>= 0.5.5` for official tier)

## Local `verify-submission` Output

```text
Paste output of:
  autocrank-evals verify-submission submissions/<suite>/YYYY-MM-DD-<slug> --verify-oracles
```

## Checklist

- [ ] This PR adds **only** new `submissions/<suite>/<YYYY-MM-DD>-<slug>/` directories (each containing `meta.json`, `summary.json`, and `results.jsonl.gz`).
- [ ] I did not edit `reports/leaderboard.md` or any existing submission directory.
- [ ] `autocrank-evals verify-submission` passed locally with zero PII/secret findings.
- [ ] If submitting an exploratory run (`k < 3`, `dev`, `alpha_rename`, or partial slice), I understand it will be listed under the Exploratory section of the leaderboard.
