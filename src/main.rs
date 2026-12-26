use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};

use autocrank_evals::compare::format_comparison;
use autocrank_evals::materialize::{MaterializeOptions, materialize_item, run_command_capture};
use autocrank_evals::runner::{EvalMode, RunOptions, run_suite};
use autocrank_evals::schema::{
    DiscoveryFilter, Split, Surface, Variant, build_manifest, check_anonymization,
    check_triage_s1_check_kind_balance, discover_items, verify_manifest,
};

#[derive(Debug, Parser)]
#[command(
    name = "autocrank-evals",
    version,
    about = "Benchmark corpus validator, runner, and comparator for autocrank"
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
    #[arg(long)]
    autocrank_bin: PathBuf,
    /// Output directory under runs/.
    #[arg(long)]
    out: PathBuf,
    /// Filter by suite (e.g. v1-core | v2-hard); repeatable.
    #[arg(long)]
    suite: Vec<String>,
    /// Filter by split (dev | holdout | private); repeatable.
    #[arg(long)]
    split: Vec<String>,
    /// Filter by surface; repeatable.
    #[arg(long)]
    surface: Vec<String>,
    /// Filter by exact item id; repeatable.
    #[arg(long)]
    id: Vec<String>,
    #[arg(long)]
    include_smoke: bool,
    #[arg(long, value_enum, default_value_t = CliVariant::Canonical)]
    variant: CliVariant,
    #[arg(long, default_value_t = 1)]
    k: usize,
    #[arg(long)]
    driver: String,
    #[arg(long)]
    model: Option<String>,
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
    /// Do not fail upfront if bwrap preflight fails.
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

#[derive(Debug, Subcommand)]
enum Commands {
    /// Validate item.toml schemas, anonymization lint, materialization, prechecks, and manifest.
    Validate {
        /// Path to corpus/ directory.
        #[arg(default_value = "corpus")]
        corpus: PathBuf,
        /// Path to compiled autocrank binary.
        #[arg(long)]
        autocrank_bin: PathBuf,
        /// Optional manifest.lock.json path (defaults to <corpus>/../manifest.lock.json).
        #[arg(long)]
        manifest: Option<PathBuf>,
        /// Write/refresh manifest.lock.json after all validations pass.
        #[arg(long)]
        write_manifest: bool,
        /// Verify manifest.lock.json hashes match disk exactly.
        #[arg(long)]
        check_manifest: bool,
    },
    /// Run a benchmark suite against a compiled autocrank binary.
    Run(Box<RunArgs>),
    /// Compare two run directories with exact Wilson CIs, paired bootstrap, and exact McNemar.
    Compare {
        /// Baseline run directory.
        run_a: PathBuf,
        /// Candidate run directory.
        run_b: PathBuf,
        #[arg(long, default_value_t = 10_000)]
        bootstrap: usize,
        #[arg(long, default_value_t = 0)]
        seed: u64,
    },
}

fn cmd_validate(
    corpus: &Path,
    autocrank_bin: &Path,
    manifest: Option<&Path>,
    write_manifest: bool,
    check_manifest: bool,
) -> Result<()> {
    let autocrank_bin = fs::canonicalize(autocrank_bin)
        .with_context(|| format!("autocrank binary not found: {}", autocrank_bin.display()))?;
    if !autocrank_bin.is_file() {
        bail!(
            "autocrank binary is not a file: {}",
            autocrank_bin.display()
        );
    }
    let corpus_root = fs::canonicalize(corpus)
        .with_context(|| format!("corpus directory not found: {}", corpus.display()))?;

    let items = discover_items(
        &corpus_root,
        &DiscoveryFilter {
            include_smoke: true,
            ..DiscoveryFilter::default()
        },
    )?;
    if items.is_empty() {
        bail!("no item.toml files found under {}", corpus_root.display());
    }

    let mut errors = Vec::new();
    errors.extend(check_triage_s1_check_kind_balance(&items)?);
    for item in &items {
        errors.extend(check_anonymization(item)?);

        let oracle_path = item.oracle_path();
        if oracle_path.is_file() {
            let args = vec![
                oracle_path.to_string_lossy().into_owned(),
                "--self-test".to_owned(),
            ];
            match run_command_capture(
                Path::new("python3"),
                &args,
                None,
                None,
                Some(Duration::from_secs(15)),
            ) {
                Ok(out) if out.timed_out => {
                    errors.push(format!(
                        "{}: oracle.py --self-test timed out (>15s)",
                        item.id
                    ));
                }
                Ok(out) if out.exit_code != Some(0) => {
                    errors.push(format!(
                        "{}: oracle.py --self-test failed (exit {:?}):\n{}\n{}",
                        item.id,
                        out.exit_code,
                        out.stdout.trim(),
                        out.stderr.trim()
                    ));
                }
                Ok(_) => {}
                Err(err) => {
                    errors.push(format!("{}: failed spawning oracle.py: {err}", item.id));
                }
            }
        }

        let mut variants = vec![Variant::Canonical];
        if item.has_alpha_rename_variant {
            variants.push(Variant::AlphaRename);
        }

        for variant in variants {
            let tmp = tempfile::Builder::new()
                .prefix(&format!("ac-eval-val-{}-", item.id))
                .tempdir()?;
            let mat = match materialize_item(
                item,
                tmp.path(),
                &MaterializeOptions {
                    autocrank_bin: &autocrank_bin,
                    variant,
                    eval_mode: "off",
                    max_eval_rounds: 3,
                    drivers_toml: None,
                    allow_api_billing: false,
                },
            ) {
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
        }
    }

    let manifest_path = manifest.map_or_else(
        || {
            corpus_root
                .parent()
                .unwrap_or(&corpus_root)
                .join("manifest.lock.json")
        },
        Path::to_path_buf,
    );
    if check_manifest {
        errors.extend(verify_manifest(&corpus_root, &manifest_path)?);
    }

    if !errors.is_empty() {
        eprintln!("FAILED corpus validation ({} error(s)):", errors.len());
        for err in &errors {
            eprintln!("  - {err}");
        }
        bail!("corpus validation failed");
    }

    if write_manifest {
        let built = build_manifest(&corpus_root)?;
        fs::write(
            &manifest_path,
            format!("{}\n", serde_json::to_string_pretty(&built)?),
        )?;
        println!(
            "Wrote {} ({} non-private item(s)).",
            manifest_path.display(),
            built.items.len()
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

fn run_cli() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Validate {
            corpus,
            autocrank_bin,
            manifest,
            write_manifest,
            check_manifest,
        } => cmd_validate(
            &corpus,
            &autocrank_bin,
            manifest.as_deref(),
            write_manifest,
            check_manifest,
        ),
        Commands::Run(args) => {
            let RunArgs {
                corpus,
                autocrank_bin,
                out,
                suite,
                split,
                surface,
                id,
                include_smoke,
                variant,
                k,
                driver,
                model,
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
            let surfaces = if surface.is_empty() {
                None
            } else {
                let mut set = BTreeSet::new();
                for s in surface {
                    set.insert(Surface::parse(&s)?);
                }
                Some(set)
            };
            let ids = if id.is_empty() {
                None
            } else {
                Some(id.into_iter().collect())
            };
            let _ = run_suite(&RunOptions {
                corpus,
                autocrank_bin,
                out_dir: out,
                suites,
                splits,
                surfaces,
                ids,
                include_smoke,
                variant: variant.into(),
                k,
                driver,
                model,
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
            })?;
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
