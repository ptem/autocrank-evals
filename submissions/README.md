# Community submissions (`submissions/`)

This directory is append-only. Each merged folder is one verified evaluation run produced by `autocrank-evals package`:

```text
submissions/
  <suite>/
    <YYYY-MM-DD>-<slug>/
      meta.json
      summary.json
      results.jsonl.gz
```

Open submission PRs from a branch named `eval/<slug>` adding one or more new `submissions/<suite>/<YYYY-MM-DD>-<slug>/` folders (up to 25 per PR) and nothing outside them. Do not modify existing submission folders or edit `reports/leaderboard.md` by hand; merging a verified PR triggers `.github/workflows/leaderboard.yml` to regenerate `reports/leaderboard.md` automatically.

You can compare any two merged bundles directly:

```bash
autocrank-evals compare submissions/<suite>/<baseline> submissions/<suite>/<candidate>
```

See [CONTRIBUTING.md](../CONTRIBUTING.md) for the full run, packaging, and PR steps.
