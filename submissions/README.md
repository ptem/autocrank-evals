# Community Evaluation Submissions (`submissions/`)

This directory is append-only. Each merged subdirectory represents one verified evaluation run produced by `autocrank-evals package`:

```text
submissions/
  <YYYY-MM-DD>-<slug>/
    meta.json
    summary.json
    results.jsonl.gz
```

## Rules

- Open submission PRs from a branch named `eval/<slug>` adding exactly one new `submissions/<YYYY-MM-DD>-<slug>/` folder and zero changes outside it.
- Do not modify existing submission folders or edit `reports/leaderboard.md` manually. Merging a verified submission triggers `.github/workflows/leaderboard.yml` to regenerate `reports/leaderboard.md`.
- Compare any two submissions directly:

```bash
autocrank-evals compare submissions/<baseline> submissions/<candidate>
```

See [CONTRIBUTING.md](../CONTRIBUTING.md) for the full submission workflow.
