use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};

use autocrank_evals::compare::format_comparison;
use autocrank_evals::eval_type::{EvalTypeId, EvalTypeRegistry, render_invoke_argv};
use autocrank_evals::materialize::{
    MaterializeOptions, build_materialize_vars, materialize_item, run_validate_commands,
};
use autocrank_evals::matrix::{MatrixRunOptions, run_matrix};
use autocrank_evals::oracle::{DEFAULT_ORACLE_TIMEOUT_SECS, run_oracle_self_test};
use autocrank_evals::runner::{
    EvalMode, RunOptions, check_sandbox_preflight, resolve_autocrank_bin, run_suite,
};
use autocrank_evals::schema::{
    DiscoveryFilter, Split, Variant, build_manifest_extended, check_anonymization,
    check_kind_balance_with_registry, discover_items_extended, verify_manifest_extended,
};
use autocrank_evals::submission::{
    LeaderboardOptions, PackageOptions, VerifySubmissionOptions, generate_leaderboard, package_run,
    verify_submission,
};
use autocrank_evals::taxonomy::{Difficulty, ItemOrigin, ItemScope};

#[derive(Debug, Parser)]
#[command(
    name = "autocrank-evals",
    version,
    about = "Config-driven benchmark corpus validator, runner, matrix harness, and comparator for autocrank"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliVariant {
    Canonical,
    #[value(name = "alpha_rename")]
    AlphaRename,
}

impl From<CliVariant> for Variant {
    fn from(v: CliVariant) -> Self {
        match v {
            CliVariant::Canonical => Self::Canonical,
            CliVariant::AlphaRename => Self::AlphaRename,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliEvalMode {
    Auto,
    Off,
}

impl From<CliEvalMode> for EvalMode {
    fn from(m: CliEvalMode) -> Self {
        match m {
            CliEvalMode::Auto => Self::Auto,
            CliEvalMode::Off => Self::Off,
        }
    }
}

#[derive(Debug, Args)]
struct RunArgs {
    #[arg(long, default_value = "corpus")]
    corpus: PathBuf,
    /// Optional directory containing declarative single-file `suites/*.toml` benchmarks.
    #[arg(long)]
    suites_dir: Option<PathBuf>,
    /// Optional directory containing custom or overridden `eval_types/*.toml` specs.
    #[arg(long)]
    eval_types_dir: Option<PathBuf>,
    /// Optional directory containing non-invasive metadata `overlays/*.toml` files.
    #[arg(long)]
    overlays_dir: Option<PathBuf>,
    /// Path to `autocrank` binary (defaults to `autocrank` on PATH).
    #[arg(long)]
    autocrank_bin: Option<PathBuf>,
    /// Output directory under runs/.
    #[arg(long)]
    out: PathBuf,
    /// Filter by suite (canonical ID e.g. referee-l2 | referee-l3 | falsify-l3, or legacy alias); repeatable.
    #[arg(long)]
    suite: Vec<String>,
    /// Filter by split (dev | holdout | private); repeatable.
    #[arg(long)]
    split: Vec<String>,
    /// Filter by eval type (alias `--surface`); repeatable.
    #[arg(long = "eval-type", alias = "surface")]
    eval_type: Vec<String>,
    /// Filter by exact item id; repeatable.
    #[arg(long)]
    id: Vec<String>,
    /// Filter by difficulty level (L1 | L2 | L3 | L4 | L5); repeatable.
    #[arg(long)]
    difficulty: Vec<String>,
    /// Filter by structural scope (single_card | multi_card | long_proof | manuscript | cook_loop); repeatable.
    #[arg(long)]
    scope: Vec<String>,
    /// Filter by item origin (human_erratum | statement_revision | computational_counterexample | llm_natural_failure | valid_control | smoke); repeatable.
    #[arg(long)]
    origin: Vec<String>,
    #[arg(long)]
    include_smoke: bool,
    #[arg(long, value_enum, default_value_t = CliVariant::Canonical)]
    variant: CliVariant,
    #[arg(long, default_value_t = 1)]
    k: usize,
    #[arg(long)]
    driver: String,
    /// Optional separate referee driver (used by `cook_pilot` evals; defaults to `--driver`).
    #[arg(long)]
    referee_driver: Option<String>,
    #[arg(long)]
    model: Option<String>,
    /// Optional separate referee model (used by `cook_pilot` evals; defaults to `--model`).
    #[arg(long)]
    referee_model: Option<String>,
    #[arg(long, default_value = "high")]
    effort: String,
    #[arg(long, value_enum, default_value_t = CliEvalMode::Auto)]
    eval_mode: CliEvalMode,
    #[arg(long, default_value_t = 3)]
    max_eval_rounds: u32,
    /// Optional custom drivers.toml for isolated config.
    #[arg(long)]
    drivers_toml: Option<PathBuf>,
    #[arg(long)]
    skip_prechecks: bool,
    #[arg(long)]
    allow_api_billing: bool,
    /// Do not fail upfront if OS sandbox preflight (`bwrap` on Linux, Seatbelt on macOS) fails.
    #[arg(long)]
    allow_no_sandbox: bool,
    #[arg(long, default_value_t = 960)]
    timeout_secs: u64,
    /// Number of concurrent trial worker threads.
    #[arg(long, short = 'j', default_value_t = 1)]
    jobs: usize,
    /// Resume an interrupted run directory by skipping completed ok/precheck_blocked trials.
    #[arg(long)]
    resume: bool,
}

#[derive(Debug, Args)]
struct ValidateArgs {
    /// Path to corpus/ directory.
    #[arg(default_value = "corpus")]
    corpus: PathBuf,
    /// Optional directory containing declarative `suites/*.toml` files.
    #[arg(long)]
    suites_dir: Option<PathBuf>,
    /// Optional directory containing custom or overridden `eval_types/*.toml` specs.
    #[arg(long)]
    eval_types_dir: Option<PathBuf>,
    /// Optional directory containing metadata `overlays/*.toml` files.
    #[arg(long)]
    overlays_dir: Option<PathBuf>,
    /// Path to `autocrank` binary (defaults to `autocrank` on PATH).
    #[arg(long)]
    autocrank_bin: Option<PathBuf>,
    /// Optional manifest.lock.json path (defaults to <corpus>/../manifest.lock.json).
    #[arg(long)]
    manifest: Option<PathBuf>,
    /// Write/refresh manifest.lock.json after all validations pass.
    #[arg(long)]
    write_manifest: bool,
    /// Verify manifest.lock.json hashes match disk exactly.
    #[arg(long)]
    check_manifest: bool,
    /// Allow running oracle.py --self-test without an OS sandbox.
    #[arg(long)]
    allow_no_sandbox: bool,
}

#[derive(Debug, Args)]
struct MatrixArgs {
    /// Path to matrix.toml configuration file.
    matrix: PathBuf,
    /// Output root directory for all matrix cells and combined report.
    #[arg(long)]
    out: PathBuf,
    /// Override `[defaults].autocrank_bin` from matrix.toml (otherwise searches PATH).
    #[arg(long)]
    autocrank_bin: Option<PathBuf>,
    /// Explicitly authorize metered cloud API / keyed HTTP targets.
    #[arg(long)]
    allow_api_billing: bool,
    /// Explicitly authorize `billing_exempt = true` on LAN/Tailscale or keyed loopback targets.
    #[arg(long)]
    allow_lan_exempt: bool,
    /// Do not fail upfront if OS sandbox preflight (`bwrap` on Linux, Seatbelt on macOS) fails.
    #[arg(long)]
    allow_no_sandbox: bool,
    /// Skip `autocrank doctor --probe --json` HTTP endpoint preflight.
    #[arg(long)]
    skip_probe: bool,
    /// Validate matrix config, billing rules, and compiled targets without executing runs.
    #[arg(long)]
    dry_run: bool,
    /// Resume interrupted matrix cells.
    #[arg(long)]
    resume: bool,
}

#[derive(Debug, Args)]
struct PackageArgs {
    /// Run directory (or nested matrix output root) under runs/ to package.
    run_dir: PathBuf,
    /// Explicit destination submission directory (e.g. submissions/falsify-l3/2026-12-31-qwen3-alice).
    #[arg(long)]
    out: Option<PathBuf>,
    /// Parent directory for auto-named submissions (defaults to `submissions/` when `--out` is omitted).
    #[arg(long)]
    out_root: Option<PathBuf>,
    #[arg(long, default_value = "corpus")]
    corpus: PathBuf,
    /// Optional directory containing declarative `suites/*.toml` benchmarks.
    #[arg(long)]
    suites_dir: Option<PathBuf>,
    /// Optional directory containing custom or overridden `eval_types/*.toml` specs.
    #[arg(long)]
    eval_types_dir: Option<PathBuf>,
    /// Optional directory containing metadata `overlays/*.toml` files.
    #[arg(long)]
    overlays_dir: Option<PathBuf>,
    /// Path to manifest.lock.json (defaults to `<corpus>/../manifest.lock.json`).
    #[arg(long)]
    manifest: Option<PathBuf>,
    /// Contributor handle or display name (single-line plain text, e.g. GitHub username).
    #[arg(long)]
    contributor: String,
    /// Serving engine label (e.g. `llama.cpp`, `vllm`, `ollama`, `openrouter`).
    #[arg(long)]
    engine: Option<String>,
    /// Model quantization label (e.g. `Q4_K_M`, `FP8`, `BF16`).
    #[arg(long)]
    quantization: Option<String>,
    /// Effective context window in tokens (e.g. `32768`).
    #[arg(long)]
    context_length: Option<u64>,
    /// Host accelerator / hardware summary (e.g. `2x RTX 4090 24GB`, `M3 Max 128GB`).
    #[arg(long)]
    hardware: Option<String>,
    /// Optional single-line run notes.
    #[arg(long)]
    notes: Option<String>,
    /// Optional extensible metadata `key=value` pairs (repeatable; stored in `submission.extra`).
    #[arg(long = "extra")]
    extra: Vec<String>,
    /// Split a multi-suite run into one submission directory per suite.
    #[arg(long)]
    split_by_suite: bool,
    /// Allow packaging/verification when the OS sandbox is unavailable.
    #[arg(long)]
    allow_no_sandbox: bool,
}

#[derive(Debug, Args)]
struct VerifySubmissionArgs {
    /// Path to a submission directory (e.g. submissions/falsify-l3/2026-12-31-...).
    submission_dir: PathBuf,
    #[arg(long, default_value = "corpus")]
    corpus: PathBuf,
    #[arg(long)]
    suites_dir: Option<PathBuf>,
    #[arg(long)]
    eval_types_dir: Option<PathBuf>,
    #[arg(long)]
    overlays_dir: Option<PathBuf>,
    #[arg(long)]
    manifest: Option<PathBuf>,
    /// Fail unless the submission qualifies for the `official` holdout tier (`k >= 3`).
    #[arg(long)]
    require_official: bool,
    /// Re-run repo-tracked `oracle.py --verify-witness` checks on reported catch witnesses.
    #[arg(long)]
    verify_oracles: bool,
    /// Allow running witness oracles without an OS sandbox when `--verify-oracles` is set.
    #[arg(long)]
    allow_no_sandbox: bool,
    /// Print full VerificationReport as JSON instead of Markdown.
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct LeaderboardArgs {
    /// Root directory containing verified append-only submission folders.
    #[arg(long, default_value = "submissions")]
    submissions: PathBuf,
    #[arg(long, default_value = "corpus")]
    corpus: PathBuf,
    #[arg(long)]
    suites_dir: Option<PathBuf>,
    #[arg(long)]
    eval_types_dir: Option<PathBuf>,
    #[arg(long)]
    overlays_dir: Option<PathBuf>,
    #[arg(long)]
    manifest: Option<PathBuf>,
    /// Output Markdown file path (prints to stdout when omitted).
    #[arg(long)]
    out: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Validate item.toml & suite schemas, anonymization lint, materialization, prechecks, and manifest.
    Validate(ValidateArgs),
    /// Run a benchmark suite against a compiled autocrank binary.
    Run(Box<RunArgs>),
    /// Execute a multi-runner, multi-model matrix.toml sweep and paired comparison report.
    Matrix(MatrixArgs),
    /// Compare two run or submission directories with exact Wilson CIs, paired bootstrap, and McNemar.
    Compare {
        /// Baseline run or submission directory.
        run_a: PathBuf,
        /// Candidate run or submission directory.
        run_b: PathBuf,
        #[arg(long, default_value_t = 10_000)]
        bootstrap: usize,
        #[arg(long, default_value_t = 0)]
        seed: u64,
    },
    /// Package a local run (or matrix output root) into sanitized append-only submission bundle(s).
    Package(Box<PackageArgs>),
    /// Verify a submission bundle's integrity, PII/secret hygiene, manifest alignment, and re-scoring.
    VerifySubmission(VerifySubmissionArgs),
    /// Regenerate the deterministic community Markdown leaderboard from verified `submissions/`.
    Leaderboard(LeaderboardArgs),
}

fn cmd_validate(args: ValidateArgs) -> Result<()> {
    let resolved_bin = resolve_autocrank_bin(args.autocrank_bin)?;
    let autocrank_bin = fs::canonicalize(&resolved_bin)
        .with_context(|| format!("autocrank binary not found: {}", resolved_bin.display()))?;
    if !autocrank_bin.is_file() {
        bail!(
            "autocrank binary is not a file: {}",
            autocrank_bin.display()
        );
    }
    let corpus_root = if args.corpus.is_dir() {
        fs::canonicalize(&args.corpus)
            .with_context(|| format!("corpus directory not found: {}", args.corpus.display()))?
    } else if args.suites_dir.as_ref().is_some_and(|p| p.is_dir()) {
        args.corpus.clone()
    } else {
        bail!("corpus directory not found: {}", args.corpus.display());
    };

    let registry = EvalTypeRegistry::load_with_overrides(args.eval_types_dir.as_deref())?;
    let items = discover_items_extended(
        &corpus_root,
        args.suites_dir.as_deref(),
        args.overlays_dir.as_deref(),
        &registry,
        &DiscoveryFilter {
            include_smoke: true,
            ..DiscoveryFilter::default()
        },
    )?;
    if items.is_empty() {
        bail!("no benchmark items found under {}", corpus_root.display());
    }

    let has_oracles = items.iter().any(|it| it.oracle_path().is_file());
    let oracle_no_sandbox = if has_oracles && !args.allow_no_sandbox {
        let (ok, _) = check_sandbox_preflight();
        !ok
    } else {
        args.allow_no_sandbox
    };

    let mut errors = Vec::new();
    errors.extend(check_kind_balance_with_registry(&items, &registry)?);
    for item in &items {
        let spec = registry.get(item.eval_type())?;
        errors.extend(check_anonymization(item)?);

        let oracle_path = item.oracle_path();
        if oracle_path.is_file()
            && let Err(err) = run_oracle_self_test(
                &oracle_path,
                item.oracle
                    .timeout_secs
                    .unwrap_or(DEFAULT_ORACLE_TIMEOUT_SECS),
                oracle_no_sandbox,
            )
        {
            errors.push(format!("{}: {err}", item.id));
        }

        let mut dry_vars = build_materialize_vars(item, &std::path::PathBuf::from("/tmp/ws"));
        dry_vars.driver = Some("validate-driver".to_owned());
        dry_vars.referee_driver = Some("validate-referee".to_owned());
        dry_vars.effort = Some("high".to_owned());
        dry_vars.eval_mode = Some("off".to_owned());
        dry_vars.max_eval_rounds = Some(3);
        if let Err(err) = render_invoke_argv(spec, &dry_vars) {
            errors.push(format!(
                "{}: invoke template missing required target fields: {err}",
                item.id
            ));
        }

        let mut variants = vec![Variant::Canonical];
        if item.has_alpha_rename_variant {
            variants.push(Variant::AlphaRename);
        }

        for variant in variants {
            let tmp = tempfile::Builder::new()
                .prefix(&format!("ac-eval-val-{}-", item.id))
                .tempdir()?;
            let mat_opts = MaterializeOptions {
                autocrank_bin: &autocrank_bin,
                variant,
                eval_mode: "off",
                max_eval_rounds: 3,
                drivers_toml: None,
                allow_api_billing: false,
                extra_scrub_env_vars: &[],
            };
            let mat = match materialize_item(spec, item, tmp.path(), &mat_opts) {
                Ok(m) => m,
                Err(err) => {
                    errors.push(format!(
                        "{} ({variant}): materialization failed: {err}",
                        item.id
                    ));
                    continue;
                }
            };

            if item.expected_precheck_clean && !mat.precheck_ok {
                let detail = if !mat.precheck_stderr.trim().is_empty() {
                    mat.precheck_stderr.trim()
                } else {
                    mat.precheck_stdout.trim()
                };
                errors.push(format!(
                    "{} ({variant}): unexpected precheck blocker:\n{detail}",
                    item.id
                ));
            } else if !item.expected_precheck_clean && mat.precheck_ok {
                errors.push(format!(
                    "{} ({variant}): expected precheck blocker, but precheck passed",
                    item.id
                ));
            }

            errors.extend(run_validate_commands(spec, item, &mat, &mat_opts)?);
        }
    }

    let manifest_path = args.manifest.unwrap_or_else(|| {
        corpus_root
            .parent()
            .unwrap_or(&corpus_root)
            .join("manifest.lock.json")
    });
    if args.check_manifest {
        errors.extend(verify_manifest_extended(
            &corpus_root,
            args.suites_dir.as_deref(),
            &registry,
            &manifest_path,
        )?);
    }

    if !errors.is_empty() {
        eprintln!("FAILED corpus validation ({} error(s)):", errors.len());
        for err in &errors {
            eprintln!("  - {err}");
        }
        bail!("corpus validation failed");
    }

    if args.write_manifest {
        let built = build_manifest_extended(&corpus_root, args.suites_dir.as_deref(), &registry)?;
        fs::write(
            &manifest_path,
            format!("{}\n", serde_json::to_string_pretty(&built)?),
        )?;
        println!(
            "Wrote {} ({} non-private item(s), {} eval_type(s)).",
            manifest_path.display(),
            built.items.len(),
            built.eval_types.len()
        );
    }

    let mut by_split: BTreeMap<Split, usize> = BTreeMap::new();
    for item in &items {
        *by_split.entry(item.split).or_insert(0) += 1;
    }
    let split_desc = by_split
        .iter()
        .map(|(s, c)| format!("{s}={c}"))
        .collect::<Vec<_>>()
        .join(", ");
    println!("OK: validated {} item(s) ({split_desc}).", items.len());
    Ok(())
}

fn default_manifest_path(corpus: &PathBuf) -> PathBuf {
    let base = fs::canonicalize(corpus).unwrap_or_else(|_| corpus.clone());
    base.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map_or_else(
            || PathBuf::from("manifest.lock.json"),
            |p| p.join("manifest.lock.json"),
        )
}

fn run_cli() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Validate(args) => cmd_validate(args),
        Commands::Run(args) => {
            let RunArgs {
                corpus,
                suites_dir,
                eval_types_dir,
                overlays_dir,
                autocrank_bin,
                out,
                suite,
                split,
                eval_type,
                id,
                difficulty,
                scope,
                origin,
                include_smoke,
                variant,
                k,
                driver,
                referee_driver,
                model,
                referee_model,
                effort,
                eval_mode,
                max_eval_rounds,
                drivers_toml,
                skip_prechecks,
                allow_api_billing,
                allow_no_sandbox,
                timeout_secs,
                jobs,
                resume,
            } = *args;
            let suites = if suite.is_empty() {
                None
            } else {
                Some(suite.into_iter().collect())
            };
            let splits = if split.is_empty() {
                None
            } else {
                let mut set = BTreeSet::new();
                for s in split {
                    set.insert(Split::parse(&s)?);
                }
                Some(set)
            };
            let surfaces = if eval_type.is_empty() {
                None
            } else {
                let mut set = BTreeSet::new();
                for s in eval_type {
                    set.insert(EvalTypeId::parse(&s)?);
                }
                Some(set)
            };
            let ids = if id.is_empty() {
                None
            } else {
                Some(id.into_iter().collect())
            };
            let difficulties = if difficulty.is_empty() {
                None
            } else {
                let mut set = BTreeSet::new();
                for d in difficulty {
                    set.insert(Difficulty::parse(&d)?);
                }
                Some(set)
            };
            let scopes = if scope.is_empty() {
                None
            } else {
                let mut set = BTreeSet::new();
                for sc in scope {
                    set.insert(ItemScope::parse(&sc)?);
                }
                Some(set)
            };
            let origins = if origin.is_empty() {
                None
            } else {
                let mut set = BTreeSet::new();
                for or_val in origin {
                    set.insert(ItemOrigin::parse(&or_val)?);
                }
                Some(set)
            };
            let autocrank_bin = resolve_autocrank_bin(autocrank_bin)?;
            let _ = run_suite(&RunOptions {
                corpus,
                suites_dir,
                eval_types_dir,
                overlays_dir,
                autocrank_bin,
                out_dir: out,
                suites,
                splits,
                surfaces,
                ids,
                difficulties,
                scopes,
                origins,
                include_smoke,
                variant: variant.into(),
                k,
                driver,
                referee_driver,
                model,
                referee_model,
                effort,
                eval_mode: eval_mode.into(),
                max_eval_rounds,
                drivers_toml,
                skip_prechecks,
                allow_api_billing,
                allow_no_sandbox,
                timeout_secs,
                jobs,
                resume,
                extra_scrub_env_vars: Vec::new(),
                serving: None,
            })?;
            Ok(())
        }
        Commands::Matrix(args) => {
            let report = run_matrix(&MatrixRunOptions {
                matrix_path: args.matrix,
                out_dir: args.out,
                autocrank_bin_override: args.autocrank_bin,
                allow_api_billing: args.allow_api_billing,
                allow_lan_exempt: args.allow_lan_exempt,
                allow_no_sandbox: args.allow_no_sandbox,
                skip_probe: args.skip_probe,
                dry_run: args.dry_run,
                resume: args.resume,
            })?;
            if args.dry_run {
                println!("Matrix dry-run validated cleanly.");
            } else {
                println!(
                    "Matrix completed ({} cell(s), {} comparison(s)).",
                    report.cells.len(),
                    report.comparisons.len()
                );
            }
            Ok(())
        }
        Commands::Compare {
            run_a,
            run_b,
            bootstrap,
            seed,
        } => {
            let report = format_comparison(&run_a, &run_b, bootstrap, seed)?;
            println!("{report}");
            Ok(())
        }
        Commands::Package(args) => {
            let PackageArgs {
                run_dir,
                out,
                out_root,
                corpus,
                suites_dir,
                eval_types_dir,
                overlays_dir,
                manifest,
                contributor,
                engine,
                quantization,
                context_length,
                hardware,
                notes,
                extra,
                split_by_suite,
                allow_no_sandbox,
            } = *args;
            let manifest_path = manifest.unwrap_or_else(|| default_manifest_path(&corpus));
            let mut extra_meta = BTreeMap::new();
            for pair in extra {
                let Some((k, v)) = pair.split_once('=') else {
                    bail!("invalid --extra `{pair}`: expected `key=value`");
                };
                let key = k.trim();
                if key.is_empty() {
                    bail!("invalid --extra `{pair}`: key must not be empty");
                }
                let parsed = serde_json::from_str::<serde_json::Value>(v.trim())
                    .unwrap_or_else(|_| serde_json::Value::String(v.trim().to_owned()));
                extra_meta.insert(key.to_owned(), parsed);
            }
            let packaged = package_run(&PackageOptions {
                run_dir,
                out_dir: out,
                out_root,
                corpus,
                suites_dir,
                eval_types_dir,
                overlays_dir,
                manifest: manifest_path,
                contributor,
                engine,
                quantization,
                context_length,
                hardware,
                notes,
                extra_meta,
                split_by_suite,
                allow_no_sandbox,
            })?;
            for p in &packaged {
                println!(
                    "Packaged {} ({:?}, {:?}, suite={}, {} items x k={}, {:.1} KB gz)",
                    p.out_dir.display(),
                    p.tier,
                    p.completeness,
                    p.suite,
                    p.items,
                    p.k,
                    (p.compressed_bytes as f64) / 1024.0
                );
            }
            Ok(())
        }
        Commands::VerifySubmission(args) => {
            let manifest_path = args
                .manifest
                .unwrap_or_else(|| default_manifest_path(&args.corpus));
            let report = verify_submission(&VerifySubmissionOptions {
                submission_dir: args.submission_dir,
                corpus: args.corpus,
                suites_dir: args.suites_dir,
                eval_types_dir: args.eval_types_dir,
                overlays_dir: args.overlays_dir,
                manifest: manifest_path,
                require_official: args.require_official,
                verify_oracles: args.verify_oracles,
                allow_no_sandbox: args.allow_no_sandbox,
                allow_historical_downgrade: false,
            })?;
            if args.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("{}", report.format_markdown());
            }
            Ok(())
        }
        Commands::Leaderboard(args) => {
            let manifest_path = args
                .manifest
                .unwrap_or_else(|| default_manifest_path(&args.corpus));
            let md = generate_leaderboard(&LeaderboardOptions {
                submissions_dir: args.submissions,
                corpus: args.corpus,
                suites_dir: args.suites_dir,
                eval_types_dir: args.eval_types_dir,
                overlays_dir: args.overlays_dir,
                manifest: manifest_path,
                out_path: args.out.clone(),
            })?;
            if let Some(ref dest) = args.out {
                println!("Wrote leaderboard to {}", dest.display());
            } else {
                print!("{md}");
            }
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match run_cli() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("FAIL: {err:#}");
            ExitCode::FAILURE
        }
    }
}
