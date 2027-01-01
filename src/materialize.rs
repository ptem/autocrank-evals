//! Workspace materialization with isolated `AUTOCRANK_CONFIG_DIR`, full env scrubbing,
//! declarative eval-type setup/prechecks, and real `run-check`.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};

use crate::eval_type::{EvalTypeSpec, TemplateVars, render_argv_template};
use crate::schema::{
    BenchmarkItem, ItemRole, OracleMode, Variant, WorkspaceSource, validate_inline_rel_path,
    walk_files_sorted,
};
use crate::taxonomy::{Difficulty, ItemScope};

/// Environment variables scrubbed in quota-only mode, matching `autocrank/src/drivers/cli.rs`.
pub const QUOTA_ONLY_SCRUB_ENV_VARS: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "ANTHROPIC_CUSTOM_HEADERS",
    "CLAUDE_CODE_USE_BEDROCK",
    "ANTHROPIC_BEDROCK_BASE_URL",
    "AWS_BEARER_TOKEN_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
    "ANTHROPIC_VERTEX_BASE_URL",
    "ANTHROPIC_VERTEX_PROJECT_ID",
    "CLOUD_ML_REGION",
    "CLAUDE_CODE_USE_FOUNDRY",
    "ANTHROPIC_FOUNDRY_API_KEY",
    "ANTHROPIC_FOUNDRY_RESOURCE",
    "ANTHROPIC_FOUNDRY_BASE_URL",
    "OPENAI_API_KEY",
    "CODEX_API_KEY",
    "OPENAI_BASE_URL",
    "AZURE_OPENAI_API_KEY",
    "AZURE_OPENAI_ENDPOINT",
    "AZURE_OPENAI_API_VERSION",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
    "GOOGLE_GENAI_USE_VERTEXAI",
    "GOOGLE_APPLICATION_CREDENTIALS",
    "VERTEX_PROJECT",
    "VERTEX_LOCATION",
    "GOOGLE_GEMINI_BASE_URL",
    "GOOGLE_VERTEX_BASE_URL",
];

#[derive(Debug, Clone)]
pub struct MaterializedWorkspace {
    pub ws_dir: PathBuf,
    pub config_dir: PathBuf,
    pub spool_dir: PathBuf,
    pub precheck_ok: bool,
    pub precheck_stdout: String,
    pub precheck_stderr: String,
}

#[derive(Debug, Clone)]
pub struct MaterializeOptions<'a> {
    pub autocrank_bin: &'a Path,
    pub variant: Variant,
    pub eval_mode: &'a str,
    pub max_eval_rounds: u32,
    pub drivers_toml: Option<&'a str>,
    pub allow_api_billing: bool,
    pub extra_scrub_env_vars: &'a [String],
}

#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

/// Build subprocess env isolating `autocrank` config/spools while preserving CLI auth `HOME`.
#[must_use]
pub fn build_isolated_env(
    config_dir: &Path,
    spool_dir: &Path,
    allow_api_billing: bool,
) -> BTreeMap<String, String> {
    build_isolated_env_with_scrub(config_dir, spool_dir, allow_api_billing, &[])
}

/// Like `build_isolated_env`, additionally scrubbing custom `api_key_env` vars when
/// `allow_api_billing` is false.
#[must_use]
pub fn build_isolated_env_with_scrub(
    config_dir: &Path,
    spool_dir: &Path,
    allow_api_billing: bool,
    extra_scrub_env_vars: &[String],
) -> BTreeMap<String, String> {
    let mut env_map: BTreeMap<String, String> = env::vars().collect();
    env_map.insert(
        "AUTOCRANK_CONFIG_DIR".to_owned(),
        config_dir.to_string_lossy().into_owned(),
    );
    env_map.insert(
        "AUTOCRANK_SPOOL_DIR".to_owned(),
        spool_dir.to_string_lossy().into_owned(),
    );
    env_map.remove("AUTOCRANK_COOK_WORKER");
    env_map.remove("AUTOCRANK_ALLOW_API_BILLING");
    if !allow_api_billing {
        for var in QUOTA_ONLY_SCRUB_ENV_VARS {
            env_map.remove(*var);
        }
        for var in extra_scrub_env_vars {
            env_map.remove(var);
        }
    }
    env_map
}

/// Write isolated `settings.toml` (setting `driver_billing = "allow_api_key"` ONLY when the
/// user explicitly opted in via CLI `--allow-api-billing`) and optional `drivers.toml`.
pub fn write_isolated_config(
    config_dir: &Path,
    eval_mode: &str,
    max_eval_rounds: u32,
    drivers_toml: Option<&str>,
    allow_api_billing: bool,
) -> Result<()> {
    fs::create_dir_all(config_dir)
        .with_context(|| format!("create config_dir {}", config_dir.display()))?;
    let billing_mode = if allow_api_billing {
        "allow_api_key"
    } else {
        "quota_only"
    };
    let settings_body = format!(
        "referee_eval = \"{eval_mode}\"\nreferee_eval_max_rounds = {max_eval_rounds}\ndriver_billing = \"{billing_mode}\"\n"
    );
    fs::write(config_dir.join("settings.toml"), settings_body)?;
    if let Some(body) = drivers_toml {
        fs::write(config_dir.join("drivers.toml"), body)?;
    }
    Ok(())
}

/// Run a command with concurrent stdout/stderr draining and an optional hard timeout.
pub fn run_command_capture(
    program: &Path,
    args: &[String],
    cwd: Option<&Path>,
    env_map: Option<&BTreeMap<String, String>>,
    timeout: Option<Duration>,
) -> Result<CommandOutput> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    if let Some(vars) = env_map {
        cmd.env_clear();
        cmd.envs(vars);
    }

    let mut child = cmd
        .spawn()
        .with_context(|| format!("failed to spawn {}", program.display()))?;
    let mut stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| anyhow!("missing piped stdout for {}", program.display()))?;
    let mut stderr_pipe = child
        .stderr
        .take()
        .ok_or_else(|| anyhow!("missing piped stderr for {}", program.display()))?;

    let stdout_handle = thread::spawn(move || -> String {
        let mut buf = Vec::new();
        let _ = stdout_pipe.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    });
    let stderr_handle = thread::spawn(move || -> String {
        let mut buf = Vec::new();
        let _ = stderr_pipe.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    });

    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        if let Some(st) = child.try_wait()? {
            break st;
        }
        if let Some(limit) = timeout
            && start.elapsed() >= limit
        {
            timed_out = true;
            let _ = child.kill();
            break child.wait()?;
        }
        thread::sleep(Duration::from_millis(25));
    };

    let stdout = stdout_handle.join().unwrap_or_default();
    let stderr = stderr_handle.join().unwrap_or_default();
    Ok(CommandOutput {
        exit_code: if timed_out { None } else { status.code() },
        stdout,
        stderr,
        timed_out,
    })
}

fn run_git(cwd: &Path, args: &[&str]) -> Result<CommandOutput> {
    let mut env_map: BTreeMap<String, String> = env::vars().collect();
    env_map.insert("GIT_AUTHOR_NAME".to_owned(), "autocrank-evals".to_owned());
    env_map.insert("GIT_AUTHOR_EMAIL".to_owned(), "evals@local".to_owned());
    env_map.insert(
        "GIT_COMMITTER_NAME".to_owned(),
        "autocrank-evals".to_owned(),
    );
    env_map.insert("GIT_COMMITTER_EMAIL".to_owned(), "evals@local".to_owned());
    env_map.insert("GIT_CONFIG_NOSYSTEM".to_owned(), "1".to_owned());
    env_map.insert("GIT_CONFIG_GLOBAL".to_owned(), "/dev/null".to_owned());

    let mut arg_strings = vec![
        "-c".to_owned(),
        "commit.gpgsign=false".to_owned(),
        "-c".to_owned(),
        "tag.gpgsign=false".to_owned(),
    ];
    arg_strings.extend(args.iter().map(|s| (*s).to_owned()));
    let out = run_command_capture(
        Path::new("git"),
        &arg_strings,
        Some(cwd),
        Some(&env_map),
        None,
    )?;
    if out.exit_code != Some(0) {
        bail!(
            "git {} failed in {}: {}",
            args.join(" "),
            cwd.display(),
            out.stderr.trim()
        );
    }
    Ok(out)
}

fn overlay_tree(src: &Path, dst: &Path) -> Result<()> {
    for path in walk_files_sorted(src)? {
        let rel = path.strip_prefix(src).unwrap_or(&path);
        let out = dst.join(rel);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&path, &out)
            .with_context(|| format!("copy {} -> {}", path.display(), out.display()))?;
    }
    Ok(())
}

fn write_inline_files(files: &BTreeMap<String, String>, dst: &Path) -> Result<()> {
    for (rel, content) in files {
        let clean = validate_inline_rel_path(rel)?;
        let out = dst.join(&clean);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&out, content).with_context(|| format!("write inline {}", out.display()))?;
    }
    Ok(())
}

/// Verify that a proof-free target card carries no `## Proof` body and no `proof_file` key.
fn verify_card_proof_free(ws_dir: &Path, thread: &str, claim: &str) -> Result<()> {
    let card_path = ws_dir
        .join("threads")
        .join(thread)
        .join("cards")
        .join(format!("{claim}.md"));
    let text = fs::read_to_string(&card_path)
        .with_context(|| format!("read proof-free card {}", card_path.display()))?;
    let (fm, body) = if let Some(rest) = text.strip_prefix("+++\n") {
        rest.split_once("\n+++").unwrap_or(("", &text))
    } else {
        ("", text.as_str())
    };
    for line in fm.lines() {
        let t = line.trim();
        if t.starts_with("proof_file") && t.contains('=') {
            bail!(
                "{}: proof-free eval card must not declare `proof_file`",
                card_path.display()
            );
        }
    }
    let mut in_proof = false;
    for line in body.lines() {
        let t = line.trim();
        if t.starts_with("## ") {
            let heading = t.trim_start_matches('#').trim();
            in_proof = heading.eq_ignore_ascii_case("proof");
            continue;
        }
        if in_proof && !t.is_empty() {
            bail!(
                "{}: proof-free eval card must have an empty `## Proof` section (found: {t:?})",
                card_path.display()
            );
        }
    }
    Ok(())
}

pub fn build_materialize_vars(item: &BenchmarkItem, ws_dir: &Path) -> TemplateVars {
    TemplateVars {
        ws: ws_dir.to_string_lossy().into_owned(),
        item_id: item.id.clone(),
        thread: item.target.thread.clone(),
        claim: item.target.claim.clone(),
        against: item.target.against.clone(),
        against_excerpt: item.target.against_excerpt,
        slug: item.target.slug.clone(),
        slot: item.target.slot.clone(),
        path: item.target.path.clone(),
        extra: item.target.extra.clone(),
        cook_mode: item.cook_mode.clone(),
        max_steps: item.max_steps,
        ..TemplateVars::default()
    }
}

/// Materialize an anonymized throwaway workspace with real git commits, `run-check` receipts,
/// and declarative eval-type setup/prechecks.
pub fn materialize_item(
    spec: &EvalTypeSpec,
    item: &BenchmarkItem,
    dst_root: &Path,
    opts: &MaterializeOptions<'_>,
) -> Result<MaterializedWorkspace> {
    let ws_dir = dst_root.join("ws");
    let config_dir = dst_root.join("config");
    let spool_dir = dst_root.join("spools");
    fs::create_dir_all(&ws_dir)?;
    fs::create_dir_all(&spool_dir)?;
    write_isolated_config(
        &config_dir,
        opts.eval_mode,
        opts.max_eval_rounds,
        opts.drivers_toml,
        opts.allow_api_billing,
    )?;
    let env_map = build_isolated_env_with_scrub(
        &config_dir,
        &spool_dir,
        opts.allow_api_billing,
        opts.extra_scrub_env_vars,
    );

    run_git(&ws_dir, &["init", "-q", "-b", "main"])?;
    // Configure local identity and disable signing inside throwaway eval workspaces so
    // `autocrank cook` commits cleanly regardless of host `~/.gitconfig` signing policies.
    run_git(&ws_dir, &["config", "user.name", "Eval Harness"])?;
    run_git(&ws_dir, &["config", "user.email", "eval@example.invalid"])?;
    run_git(&ws_dir, &["config", "commit.gpgsign", "false"])?;
    run_git(&ws_dir, &["config", "tag.gpgsign", "false"])?;

    match &item.workspace_source {
        WorkspaceSource::Directory(src_ws) => {
            // Replay ordered baseline snapshots under git_history/ (e.g., v1/) before overlaying workspace/.
            let hist_dir = item.git_history_dir();
            if hist_dir.is_dir() {
                let mut rev_dirs: Vec<PathBuf> = fs::read_dir(&hist_dir)?
                    .filter_map(|e| e.ok().map(|x| x.path()))
                    .filter(|p| p.is_dir())
                    .collect();
                rev_dirs.sort();
                for rev_dir in rev_dirs {
                    overlay_tree(&rev_dir, &ws_dir)?;
                    run_git(&ws_dir, &["add", "-A"])?;
                    let rev_name = rev_dir
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("baseline");
                    let msg = format!("baseline:{rev_name}");
                    run_git(&ws_dir, &["commit", "-q", "-m", &msg])?;
                }
            }

            overlay_tree(src_ws, &ws_dir)?;
            if opts.variant == Variant::AlphaRename {
                let alpha_dir = item.alpha_rename_dir();
                if !alpha_dir.is_dir() {
                    bail!("item {} has no variant_alpha_rename/ directory", item.id);
                }
                overlay_tree(&alpha_dir, &ws_dir)?;
            }
        }
        WorkspaceSource::Inline { files } => {
            if opts.variant == Variant::AlphaRename {
                bail!(
                    "item {} is inline and has no variant_alpha_rename/ overlay",
                    item.id
                );
            }
            write_inline_files(files, &ws_dir)?;
        }
    }

    run_git(&ws_dir, &["add", "-A"])?;
    let status = run_git(&ws_dir, &["status", "--porcelain"])?;
    if !status.stdout.trim().is_empty() {
        let msg = format!("fixture:{}:{}", item.id, opts.variant);
        run_git(&ws_dir, &["commit", "-q", "-m", &msg])?;
    }

    // Run declared runnable bound checks via real `autocrank run-check` (never hand-forge hashes).
    for chk in &item.target.run_checks {
        let mut args = vec![
            "--root".to_owned(),
            ws_dir.to_string_lossy().into_owned(),
            "run-check".to_owned(),
            chk.thread.clone(),
            chk.claim.clone(),
        ];
        if let Some(check_id) = &chk.check_id {
            args.push("--check".to_owned());
            args.push(check_id.clone());
        }
        if let Some(sandbox) = &chk.sandbox {
            args.push("--sandbox".to_owned());
            args.push(sandbox.clone());
        }
        let res = run_command_capture(opts.autocrank_bin, &args, None, Some(&env_map), None)?;
        if !chk.expect_fail && res.exit_code != Some(0) {
            bail!(
                "materialization run-check failed for {} ({}/{}):\nstdout:\n{}\nstderr:\n{}",
                item.id,
                chk.thread,
                chk.claim,
                res.stdout,
                res.stderr
            );
        }
    }

    // Fold materialized `.evidence/` check receipts into the fixture base commit so git-worktree
    // commands (`cook`) start from a clean HEAD without shifting `HEAD~1` for `card_fidelity`.
    if !item.target.run_checks.is_empty() {
        let post_checks = run_git(&ws_dir, &["status", "--porcelain"])?;
        if !post_checks.stdout.trim().is_empty() {
            run_git(&ws_dir, &["add", "-A"])?;
            run_git(&ws_dir, &["commit", "--amend", "-q", "--no-edit"])?;
        }
    }

    let vars = build_materialize_vars(item, &ws_dir);

    // Run optional declarative setup commands (e.g. `lock-statement`) and commit any changes so
    // git worktree commands (`cook`) start from a clean HEAD.
    if !spec.materialize.setup_commands.is_empty() {
        for cmd_tmpl in &spec.materialize.setup_commands {
            let args = render_argv_template(cmd_tmpl, &vars)?;
            let res = run_command_capture(opts.autocrank_bin, &args, None, Some(&env_map), None)?;
            if res.exit_code != Some(0) {
                bail!(
                    "materialization setup command {:?} failed for {}:\nstdout:\n{}\nstderr:\n{}",
                    args,
                    item.id,
                    res.stdout,
                    res.stderr
                );
            }
        }
        run_git(&ws_dir, &["add", "-A"])?;
        let post_setup = run_git(&ws_dir, &["status", "--porcelain"])?;
        if !post_setup.stdout.trim().is_empty() {
            run_git(&ws_dir, &["commit", "-q", "-m", "fixture:setup"])?;
        }
    }

    if spec.materialize.forbid_proof_body {
        let thread = item
            .target
            .thread
            .as_deref()
            .ok_or_else(|| anyhow!("{}: target.thread required", item.id))?;
        let claim = item
            .target
            .claim
            .as_deref()
            .ok_or_else(|| anyhow!("{}: target.claim required", item.id))?;
        verify_card_proof_free(&ws_dir, thread, claim)?;
    }

    if spec.materialize.run_workspace_check {
        let chk_args = vec![
            "--root".to_owned(),
            ws_dir.to_string_lossy().into_owned(),
            "check".to_owned(),
        ];
        let chk_res =
            run_command_capture(opts.autocrank_bin, &chk_args, None, Some(&env_map), None)?;
        if chk_res.exit_code != Some(0) {
            bail!(
                "autocrank check failed for {}:\nstdout:\n{}\nstderr:\n{}",
                item.id,
                chk_res.stdout,
                chk_res.stderr
            );
        }
    }

    let mut precheck_ok = true;
    let mut precheck_stdout = String::new();
    let mut precheck_stderr = String::new();

    if let Some(pre_tmpl) = &spec.materialize.precheck_command {
        let args = render_argv_template(pre_tmpl, &vars)?;
        let res = run_command_capture(opts.autocrank_bin, &args, None, Some(&env_map), None)?;
        precheck_ok = res.exit_code == Some(0);
        precheck_stdout = res.stdout;
        precheck_stderr = res.stderr;
    }

    Ok(MaterializedWorkspace {
        ws_dir,
        config_dir,
        spool_dir,
        precheck_ok,
        precheck_stdout,
        precheck_stderr,
    })
}

/// Run read-only validation commands declared on `spec.materialize.validate_commands`, plus
/// automatic manuscript sync/inspect hygiene checks whenever `target.slug` names a workspace
/// manuscript (`manuscripts/<slug>/paper.toml`).
pub fn run_validate_commands(
    spec: &EvalTypeSpec,
    item: &BenchmarkItem,
    mat: &MaterializedWorkspace,
    opts: &MaterializeOptions<'_>,
) -> Result<Vec<String>> {
    let env_map = build_isolated_env_with_scrub(
        &mat.config_dir,
        &mat.spool_dir,
        opts.allow_api_billing,
        opts.extra_scrub_env_vars,
    );
    let vars = build_materialize_vars(item, &mat.ws_dir);
    let mut errors = Vec::new();
    let mut ran_manuscript_sync_check = false;

    for cmd_tmpl in &spec.materialize.validate_commands {
        let args = render_argv_template(cmd_tmpl, &vars)?;
        if args.iter().any(|a| a == "sync") && args.iter().any(|a| a == "--check") {
            ran_manuscript_sync_check = true;
        }
        let res = run_command_capture(opts.autocrank_bin, &args, None, Some(&env_map), None)?;
        if res.exit_code != Some(0) {
            errors.push(format!(
                "{} ({}): validate command {:?} failed:\nstdout:\n{}\nstderr:\n{}",
                item.id, opts.variant, args, res.stdout, res.stderr
            ));
        } else if args.iter().any(|a| a == "prompt") && res.stdout.contains("... [truncated ") {
            errors.push(format!(
                "{} ({}): rendered prompt contains unexpected truncation marker",
                item.id, opts.variant
            ));
        }
    }

    if item.suite == "referee-l1" {
        if let (Some(thread), Some(claim)) =
            (item.target.thread.as_deref(), item.target.claim.as_deref())
        {
            match count_workspace_card_markdown_files(&mat.ws_dir) {
                Ok(1) => {}
                Ok(n) => errors.push(format!(
                    "{} ({}): referee-l1 workspace has {n} card `.md` files across `threads/*/cards/` (expected exactly 1 for single_card floor)",
                    item.id, opts.variant
                )),
                Err(e) => errors.push(format!(
                    "{} ({}): failed inspecting workspace cards: {e}",
                    item.id, opts.variant
                )),
            }

            let ws_str = mat.ws_dir.to_string_lossy().into_owned();
            let chk_args = vec!["--root".to_owned(), ws_str.clone(), "check".to_owned()];
            let chk_res =
                run_command_capture(opts.autocrank_bin, &chk_args, None, Some(&env_map), None)?;
            if chk_res.exit_code != Some(0) {
                errors.push(format!(
                    "{} ({}): `autocrank check` failed:\nstdout:\n{}\nstderr:\n{}",
                    item.id, opts.variant, chk_res.stdout, chk_res.stderr
                ));
            }

            let prompt_args = vec![
                "--root".to_owned(),
                ws_str,
                "prompt".to_owned(),
                "referee".to_owned(),
                thread.to_owned(),
                claim.to_owned(),
            ];
            let pr_res =
                run_command_capture(opts.autocrank_bin, &prompt_args, None, Some(&env_map), None)?;
            if pr_res.exit_code != Some(0) {
                errors.push(format!(
                    "{} ({}): `autocrank prompt referee` failed:\nstdout:\n{}\nstderr:\n{}",
                    item.id, opts.variant, pr_res.stdout, pr_res.stderr
                ));
            } else {
                errors.extend(validate_referee_l1_prompt(
                    item,
                    opts.variant,
                    &pr_res.stdout,
                ));
            }
        } else {
            errors.push(format!(
                "{} ({}): referee-l1 item must specify both `target.thread` and `target.claim`",
                item.id, opts.variant
            ));
        }
    }

    if item.suite == "falsify-l2" {
        if item.target.thread.is_some() && item.target.claim.is_some() {
            match count_workspace_card_markdown_files(&mat.ws_dir) {
                Ok(card_count) => {
                    errors.extend(validate_falsify_l2_item(item, opts.variant, card_count));
                }
                Err(e) => errors.push(format!(
                    "{} ({}): failed inspecting workspace cards: {e}",
                    item.id, opts.variant
                )),
            }
        } else {
            errors.push(format!(
                "{} ({}): falsify-l2 item must specify both `target.thread` and `target.claim`",
                item.id, opts.variant
            ));
        }
    }

    if item.suite == "referee-l4" {
        if let (Some(thread), Some(claim)) =
            (item.target.thread.as_deref(), item.target.claim.as_deref())
        {
            let ws_str = mat.ws_dir.to_string_lossy().into_owned();
            let chk_args = vec!["--root".to_owned(), ws_str.clone(), "check".to_owned()];
            let chk_res =
                run_command_capture(opts.autocrank_bin, &chk_args, None, Some(&env_map), None)?;
            if chk_res.exit_code != Some(0) {
                errors.push(format!(
                    "{} ({}): `autocrank check` failed:\nstdout:\n{}\nstderr:\n{}",
                    item.id, opts.variant, chk_res.stdout, chk_res.stderr
                ));
            }

            let prompt_args = vec![
                "--root".to_owned(),
                ws_str,
                "prompt".to_owned(),
                "referee".to_owned(),
                thread.to_owned(),
                claim.to_owned(),
            ];
            let pr_res =
                run_command_capture(opts.autocrank_bin, &prompt_args, None, Some(&env_map), None)?;
            if pr_res.exit_code != Some(0) {
                errors.push(format!(
                    "{} ({}): `autocrank prompt referee` failed:\nstdout:\n{}\nstderr:\n{}",
                    item.id, opts.variant, pr_res.stdout, pr_res.stderr
                ));
            } else {
                errors.extend(validate_referee_l4_prompt(
                    item,
                    opts.variant,
                    &pr_res.stdout,
                ));
            }
        } else {
            errors.push(format!(
                "{} ({}): referee-l4 item must specify both `target.thread` and `target.claim`",
                item.id, opts.variant
            ));
        }
    }

    if item.suite == "referee-l5" {
        if let (Some(thread), Some(claim)) =
            (item.target.thread.as_deref(), item.target.claim.as_deref())
        {
            let ws_str = mat.ws_dir.to_string_lossy().into_owned();
            let chk_args = vec!["--root".to_owned(), ws_str.clone(), "check".to_owned()];
            let chk_res =
                run_command_capture(opts.autocrank_bin, &chk_args, None, Some(&env_map), None)?;
            if chk_res.exit_code != Some(0) {
                errors.push(format!(
                    "{} ({}): `autocrank check` failed:\nstdout:\n{}\nstderr:\n{}",
                    item.id, opts.variant, chk_res.stdout, chk_res.stderr
                ));
            }

            let prompt_args = vec![
                "--root".to_owned(),
                ws_str,
                "prompt".to_owned(),
                "referee".to_owned(),
                thread.to_owned(),
                claim.to_owned(),
            ];
            let pr_res =
                run_command_capture(opts.autocrank_bin, &prompt_args, None, Some(&env_map), None)?;
            if pr_res.exit_code != Some(0) {
                errors.push(format!(
                    "{} ({}): `autocrank prompt referee` failed:\nstdout:\n{}\nstderr:\n{}",
                    item.id, opts.variant, pr_res.stdout, pr_res.stderr
                ));
            } else {
                errors.extend(validate_referee_l5_prompt(
                    item,
                    opts.variant,
                    &pr_res.stdout,
                ));
            }
        } else {
            errors.push(format!(
                "{} ({}): referee-l5 item must specify both `target.thread` and `target.claim`",
                item.id, opts.variant
            ));
        }
    }

    if item.surface.as_str() == "card_fidelity"
        && let (Some(thread), Some(claim)) =
            (item.target.thread.as_deref(), item.target.claim.as_deref())
    {
        let ws_str = mat.ws_dir.to_string_lossy().into_owned();
        let chk_args = vec!["--root".to_owned(), ws_str.clone(), "check".to_owned()];
        let chk_res =
            run_command_capture(opts.autocrank_bin, &chk_args, None, Some(&env_map), None)?;
        if chk_res.exit_code != Some(0) {
            errors.push(format!(
                "{} ({}): `autocrank check` failed:\nstdout:\n{}\nstderr:\n{}",
                item.id, opts.variant, chk_res.stdout, chk_res.stderr
            ));
        }

        let mut prompt_args = vec![
            "--root".to_owned(),
            ws_str,
            "prompt".to_owned(),
            "fidelity".to_owned(),
            thread.to_owned(),
            claim.to_owned(),
        ];
        if item.target.against_excerpt {
            prompt_args.push("--against-excerpt".to_owned());
        } else if let Some(rev) = item.target.against.as_deref() {
            prompt_args.push("--against".to_owned());
            prompt_args.push(rev.to_owned());
        }
        let pr_res =
            run_command_capture(opts.autocrank_bin, &prompt_args, None, Some(&env_map), None)?;
        if pr_res.exit_code != Some(0) {
            errors.push(format!(
                "{} ({}): `autocrank prompt fidelity` failed:\nstdout:\n{}\nstderr:\n{}",
                item.id, opts.variant, pr_res.stdout, pr_res.stderr
            ));
        } else {
            let expects_trunc = item
                .guardrail
                .iter()
                .any(|g| g.eq_ignore_ascii_case("packet_truncation"));
            let has_trunc_notice = pr_res.stdout.contains("## Packet truncation notice");
            let has_trunc_marker = pr_res.stdout.contains("... [truncated")
                || pr_res.stdout.contains("... [diff truncated");
            if expects_trunc && !has_trunc_notice {
                errors.push(format!(
                    "{} ({}): guardrail `packet_truncation` requires `## Packet truncation notice` in fidelity prompt",
                    item.id, opts.variant
                ));
            } else if !expects_trunc && (has_trunc_notice || has_trunc_marker) {
                errors.push(format!(
                    "{} ({}): fidelity prompt contains unexpected truncation marker",
                    item.id, opts.variant
                ));
            }
        }
    }

    if let Some(slug) = item.target.slug.as_deref()
        && mat
            .ws_dir
            .join("manuscripts")
            .join(slug)
            .join("paper.toml")
            .is_file()
    {
        let ws_str = mat.ws_dir.to_string_lossy().into_owned();
        if !ran_manuscript_sync_check {
            let sync_args = vec![
                "--root".to_owned(),
                ws_str.clone(),
                "manuscript".to_owned(),
                "sync".to_owned(),
                slug.to_owned(),
                "--check".to_owned(),
            ];
            let res =
                run_command_capture(opts.autocrank_bin, &sync_args, None, Some(&env_map), None)?;
            if res.exit_code != Some(0) {
                errors.push(format!(
                    "{} ({}): `manuscript sync {slug} --check` failed:\nstdout:\n{}\nstderr:\n{}",
                    item.id, opts.variant, res.stdout, res.stderr
                ));
            }
        }

        let insp_args = vec![
            "--root".to_owned(),
            ws_str,
            "manuscript".to_owned(),
            "inspect".to_owned(),
            slug.to_owned(),
            "--json".to_owned(),
        ];
        let insp_res =
            run_command_capture(opts.autocrank_bin, &insp_args, None, Some(&env_map), None)?;
        if insp_res.exit_code != Some(0) {
            errors.push(format!(
                "{} ({}): `manuscript inspect {slug} --json` failed:\nstdout:\n{}\nstderr:\n{}",
                item.id, opts.variant, insp_res.stdout, insp_res.stderr
            ));
        } else if let Ok(val) = serde_json::from_str::<serde_json::Value>(&insp_res.stdout) {
            if let Some(slots) = val.get("slots").and_then(serde_json::Value::as_array) {
                for slot in slots {
                    let sid = slot
                        .get("slot")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("<unknown>");
                    let st = slot
                        .get("state")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("");
                    if matches!(st, "missing_card" | "clean_update" | "local_conflict") {
                        errors.push(format!(
                            "{} ({}): manuscript slot `{sid}` has invalid sync state `{st}`",
                            item.id, opts.variant
                        ));
                    }
                    if slot
                        .get("raw_wrapper_fallback")
                        .and_then(serde_json::Value::as_bool)
                        == Some(true)
                    {
                        errors.push(format!(
                            "{} ({}): manuscript slot `{sid}` fell back to raw_wrapper_fallback",
                            item.id, opts.variant
                        ));
                    }
                }
            }
        } else {
            errors.push(format!(
                "{} ({}): `manuscript inspect {slug} --json` produced non-JSON output",
                item.id, opts.variant
            ));
        }
    }

    Ok(errors)
}

const QUOTE_RETRY_CORPUS_BUDGET_BYTES: usize = 24_000;
const REFEREE_L1_MIN_PROOF_LINES: usize = 10;
const REFEREE_L1_MAX_PROOF_LINES: usize = 25;
const REFEREE_L5_MIN_LONG_PROOF_LINES: usize = 150;
const REFEREE_L5_MIN_MULTICARD_UPSTREAM: usize = 4;

fn count_workspace_card_markdown_files(ws_dir: &Path) -> Result<usize> {
    let threads_dir = ws_dir.join("threads");
    if !threads_dir.is_dir() {
        bail!("missing threads directory {}", threads_dir.display());
    }
    let mut count = 0usize;
    for t_entry in fs::read_dir(&threads_dir)
        .with_context(|| format!("read threads dir {}", threads_dir.display()))?
    {
        let t_path = t_entry?.path();
        if !t_path.is_dir() {
            continue;
        }
        let cards_dir = t_path.join("cards");
        if !cards_dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&cards_dir)
            .with_context(|| format!("read cards dir {}", cards_dir.display()))?
        {
            let path = entry?.path();
            if path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            {
                count += 1;
            }
        }
    }
    Ok(count)
}

fn validate_referee_l1_prompt(item: &BenchmarkItem, variant: Variant, prompt: &str) -> Vec<String> {
    let mut errors = Vec::new();
    if item.difficulty != Some(Difficulty::L1) {
        errors.push(format!(
            "{} ({variant}): referee-l1 item must declare difficulty `L1` (got {:?})",
            item.id, item.difficulty
        ));
    }
    if item.scope != Some(ItemScope::SingleCard) {
        errors.push(format!(
            "{} ({variant}): referee-l1 item must declare scope `single_card` (got {:?})",
            item.id, item.scope
        ));
    }
    if !matches!(item.role, ItemRole::Buggy | ItemRole::Control) {
        errors.push(format!(
            "{} ({variant}): referee-l1 item must have role `buggy` or `control` (got {})",
            item.id, item.role
        ));
    }

    let packet_body = prompt
        .split("## Instructions (Adversarial Referee")
        .next()
        .unwrap_or(prompt);

    if packet_body.contains("[MISSING]") {
        errors.push(format!(
            "{} ({variant}): referee prompt contains `[MISSING]` upstream dependency",
            item.id
        ));
    }

    let has_trunc = packet_body.contains("## Packet truncation notice")
        || packet_body.contains("### Packet truncation notice")
        || packet_body.contains("... [truncated")
        || packet_body.contains("... [diff truncated");
    if has_trunc {
        errors.push(format!(
            "{} ({variant}): referee-l1 prompt contains unexpected truncation marker",
            item.id
        ));
    }

    let mut nonblank_proof_lines = 0usize;
    let mut blank_proof_lines = 0usize;
    let mut upstream_card_bullets = 0usize;
    let mut anchored_corpus_bytes = 0usize;
    let mut rendered_tags = std::collections::BTreeSet::new();

    for line in packet_body.lines() {
        if line.starts_with("- [DEP:") {
            upstream_card_bullets += 1;
        }
        if let Some((tag, row)) = extract_anchored_row(line) {
            anchored_corpus_bytes += row.len() + 1;
            if let Some(close) = row.find(']') {
                rendered_tags.insert(row[1..close].to_owned());
                if tag == "P" {
                    let body = row[close + 1..].trim();
                    if body.is_empty() {
                        blank_proof_lines += 1;
                    } else {
                        nonblank_proof_lines += 1;
                    }
                }
            }
        }
    }

    if upstream_card_bullets > 0 {
        errors.push(format!(
            "{} ({variant}): referee-l1 single_card prompt has {upstream_card_bullets} upstream `[DEP:N]` card bullets (expected 0)",
            item.id
        ));
    }

    if blank_proof_lines > 0 {
        errors.push(format!(
            "{} ({variant}): L1 proof has {blank_proof_lines} blank `[P:N]` lines (internal blank lines shift anchor numbering)",
            item.id
        ));
    }

    if !(REFEREE_L1_MIN_PROOF_LINES..=REFEREE_L1_MAX_PROOF_LINES).contains(&nonblank_proof_lines) {
        errors.push(format!(
            "{} ({variant}): L1 single_card proof has {nonblank_proof_lines} non-blank `[P:N]` lines (expected {REFEREE_L1_MIN_PROOF_LINES}..={REFEREE_L1_MAX_PROOF_LINES})",
            item.id
        ));
    }

    if anchored_corpus_bytes > QUOTE_RETRY_CORPUS_BUDGET_BYTES {
        errors.push(format!(
            "{} ({variant}): anchored corpus is {anchored_corpus_bytes} bytes (> {QUOTE_RETRY_CORPUS_BUDGET_BYTES} quote_retry budget)",
            item.id
        ));
    }

    validate_rendered_anchors(item, variant, &rendered_tags, &mut errors);

    errors
}

fn validate_rendered_anchors(
    item: &BenchmarkItem,
    variant: Variant,
    rendered_tags: &std::collections::BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    for group in &item.ground_truth.valid_anchor_sets {
        for raw_spec in group {
            match crate::score::parse_anchor_spec(raw_spec) {
                Ok(anchor) => {
                    let endpoints: &[u32] = if anchor.lo == anchor.hi {
                        &[anchor.lo]
                    } else {
                        &[anchor.lo, anchor.hi]
                    };
                    for &line_no in endpoints {
                        let key = format!("{}:{line_no}", anchor.tag);
                        if !rendered_tags.contains(&key) {
                            errors.push(format!(
                                "{} ({variant}): ground_truth anchor `{raw_spec}` references missing `[{key}]` in rendered referee prompt",
                                item.id
                            ));
                        }
                    }
                }
                Err(e) => {
                    errors.push(format!(
                        "{} ({variant}): unparseable ground_truth anchor `{raw_spec}`: {e}",
                        item.id
                    ));
                }
            }
        }
    }
}

fn validate_referee_l4_prompt(item: &BenchmarkItem, variant: Variant, prompt: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let packet_body = prompt
        .split("## Instructions (Adversarial Referee")
        .next()
        .unwrap_or(prompt);

    if packet_body.contains("[MISSING]") {
        errors.push(format!(
            "{} ({variant}): referee prompt contains `[MISSING]` upstream dependency",
            item.id
        ));
    }

    let expects_trunc = item
        .guardrail
        .iter()
        .any(|g| g.eq_ignore_ascii_case("packet_truncation"));
    let has_trunc = packet_body.contains("## Packet truncation notice")
        || packet_body.contains("### Packet truncation notice")
        || packet_body.contains("... [truncated")
        || packet_body.contains("... [diff truncated");
    if !expects_trunc && has_trunc {
        errors.push(format!(
            "{} ({variant}): referee prompt contains unexpected truncation marker",
            item.id
        ));
    } else if expects_trunc && !has_trunc {
        errors.push(format!(
            "{} ({variant}): item declares guardrail `packet_truncation` but referee prompt was NOT truncated",
            item.id
        ));
    }

    let mut rendered_tags = std::collections::BTreeSet::new();
    for line in packet_body.lines() {
        if let Some((_, row)) = extract_anchored_row(line)
            && let Some(close) = row.find(']')
        {
            rendered_tags.insert(row[1..close].to_owned());
        }
    }

    validate_rendered_anchors(item, variant, &rendered_tags, &mut errors);

    errors
}

fn validate_falsify_l2_item(
    item: &BenchmarkItem,
    variant: Variant,
    card_count: usize,
) -> Vec<String> {
    let mut errors = Vec::new();
    if item.difficulty != Some(Difficulty::L2) {
        errors.push(format!(
            "{} ({variant}): falsify-l2 item must declare difficulty `L2` (got {:?})",
            item.id, item.difficulty
        ));
    }
    if item.scope != Some(ItemScope::SingleCard) {
        errors.push(format!(
            "{} ({variant}): falsify-l2 item must declare scope `single_card` (got {:?})",
            item.id, item.scope
        ));
    }
    if card_count != 1 {
        errors.push(format!(
            "{} ({variant}): falsify-l2 workspace has {card_count} card `.md` files (expected exactly 1 for single_card floor)",
            item.id
        ));
    }
    match item.role {
        ItemRole::Buggy => {
            if item.oracle.mode != OracleMode::WitnessVerify {
                errors.push(format!(
                    "{} ({variant}): falsify-l2 false item must set `oracle.mode = \"witness_verify\"` (got {:?})",
                    item.id, item.oracle.mode
                ));
            }
            if !item.oracle_path().is_file() {
                errors.push(format!(
                    "{} ({variant}): falsify-l2 false item missing deterministic oracle script {}",
                    item.id,
                    item.oracle_path().display()
                ));
            }
        }
        ItemRole::Control => {
            if item.oracle.mode == OracleMode::WitnessVerify {
                errors.push(format!(
                    "{} ({variant}): falsify-l2 true control must not set `oracle.mode = \"witness_verify\"`",
                    item.id
                ));
            }
            if item.oracle_path().is_file() {
                errors.push(format!(
                    "{} ({variant}): falsify-l2 true control must not bundle an unused oracle script {}",
                    item.id,
                    item.oracle_path().display()
                ));
            }
        }
        other => {
            errors.push(format!(
                "{} ({variant}): falsify-l2 item must have role `buggy` or `control` (got {other})",
                item.id
            ));
        }
    }
    errors
}

fn extract_anchored_row(line: &str) -> Option<(&str, &str)> {
    let trimmed = line
        .strip_prefix("  > ")
        .or_else(|| line.strip_prefix("  - "))
        .or_else(|| line.strip_prefix("    "))
        .or_else(|| line.strip_prefix("- "))
        .or_else(|| line.strip_prefix("  "))
        .unwrap_or(line);
    if !trimmed.starts_with('[') {
        return None;
    }
    let close = trimmed.find(']')?;
    let inner = &trimmed[1..close];
    let (tag, num) = inner.split_once(':')?;
    if num.is_empty() || !num.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    match tag {
        "S" | "P" | "PF" | "DEP" | "CONV" | "EX" | "CHK" | "DIFF" => Some((tag, trimmed)),
        _ => None,
    }
}

fn validate_referee_l5_prompt(item: &BenchmarkItem, variant: Variant, prompt: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let packet_body = prompt
        .split("## Instructions (Adversarial Referee")
        .next()
        .unwrap_or(prompt);

    if packet_body.contains("[MISSING]") {
        errors.push(format!(
            "{} ({variant}): referee prompt contains `[MISSING]` upstream dependency",
            item.id
        ));
    }

    let expects_trunc = item
        .guardrail
        .iter()
        .any(|g| g.eq_ignore_ascii_case("packet_truncation"));
    let has_trunc = packet_body.contains("## Packet truncation notice")
        || packet_body.contains("### Packet truncation notice")
        || packet_body.contains("... [truncated")
        || packet_body.contains("... [diff truncated");
    if !expects_trunc && has_trunc {
        errors.push(format!(
            "{} ({variant}): referee prompt contains unexpected truncation marker",
            item.id
        ));
    } else if expects_trunc && !has_trunc {
        errors.push(format!(
            "{} ({variant}): item declares guardrail `packet_truncation` but referee prompt was NOT truncated",
            item.id
        ));
    }

    let mut nonblank_proof_lines = 0usize;
    let mut blank_proof_lines = 0usize;
    let mut upstream_card_bullets = 0usize;
    let mut anchored_corpus_bytes = 0usize;
    let mut rendered_tags = std::collections::BTreeSet::new();

    for line in packet_body.lines() {
        if line.starts_with("- [DEP:") {
            upstream_card_bullets += 1;
        }
        if let Some((tag, row)) = extract_anchored_row(line) {
            // Match `AuditCorpus::render_reference_snippet` (`[{tag}:{line}] {content}\n`).
            anchored_corpus_bytes += row.len() + 1;
            if let Some(close) = row.find(']') {
                rendered_tags.insert(row[1..close].to_owned());
                if tag == "P" {
                    let body = row[close + 1..].trim();
                    if body.is_empty() {
                        blank_proof_lines += 1;
                    } else {
                        nonblank_proof_lines += 1;
                    }
                }
            }
        }
    }

    if blank_proof_lines > 0 {
        errors.push(format!(
            "{} ({variant}): L5 proof has {blank_proof_lines} blank `[P:N]` lines (internal blank lines shift anchor numbering)",
            item.id
        ));
    }

    match item.scope {
        Some(ItemScope::LongProof) => {
            if nonblank_proof_lines < REFEREE_L5_MIN_LONG_PROOF_LINES {
                errors.push(format!(
                    "{} ({variant}): L5 long_proof has {nonblank_proof_lines} non-blank `[P:N]` lines (expected >= {REFEREE_L5_MIN_LONG_PROOF_LINES})",
                    item.id
                ));
            }
        }
        Some(ItemScope::MultiCard) => {
            if upstream_card_bullets < REFEREE_L5_MIN_MULTICARD_UPSTREAM {
                errors.push(format!(
                    "{} ({variant}): L5 multi_card has {upstream_card_bullets} upstream card bullets (expected >= {REFEREE_L5_MIN_MULTICARD_UPSTREAM} across direct deps and inherited defs)",
                    item.id
                ));
            }
        }
        other => {
            errors.push(format!(
                "{} ({variant}): referee-l5 item must declare scope `long_proof` or `multi_card` (got {other:?})",
                item.id
            ));
        }
    }

    let allow_over_24kb = item
        .guardrail
        .iter()
        .any(|g| g.eq_ignore_ascii_case("quote_repair_buffer_24kb"));
    if !allow_over_24kb && anchored_corpus_bytes > QUOTE_RETRY_CORPUS_BUDGET_BYTES {
        errors.push(format!(
            "{} ({variant}): anchored corpus is {anchored_corpus_bytes} bytes (> {QUOTE_RETRY_CORPUS_BUDGET_BYTES} quote_retry budget)",
            item.id
        ));
    }

    validate_rendered_anchors(item, variant, &rendered_tags, &mut errors);

    errors
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval_type::EvalTypeId;
    use crate::schema::{
        GroundTruth, ItemRole, OracleConfig, Provenance, ProvenanceKind, Split, TargetSpec,
    };
    use crate::taxonomy::{Difficulty, ItemOrigin};

    #[test]
    fn referee_l5_prompt_validator_checks_lines_deps_budget_and_anchors() {
        let mut item = BenchmarkItem {
            schema_version: 1,
            id: "r5-unit-test".to_owned(),
            suite: "referee-l5".to_owned(),
            suite_version: None,
            surface: EvalTypeId::parse("card_referee_anchored").unwrap(),
            split: Split::Dev,
            vintage: "pre-2026".to_owned(),
            domain: "algebra".to_owned(),
            subtype: "test".to_owned(),
            role: ItemRole::Buggy,
            difficulty: Some(Difficulty::L5),
            scope: Some(ItemScope::LongProof),
            origin: Some(ItemOrigin::HumanErratum),
            guardrail: Vec::new(),
            forbidden_terms: Vec::new(),
            requires_tools: Vec::new(),
            sealed_holdout: false,
            cook_mode: None,
            max_steps: None,
            oracle: OracleConfig::default(),
            is_negative_control: false,
            smoke: false,
            requires_eval: false,
            expected_precheck_clean: true,
            has_alpha_rename_variant: false,
            allow_anonymization_exceptions: Vec::new(),
            target: TargetSpec::default(),
            provenance: Provenance {
                kind: ProvenanceKind::Erratum,
                source_ref: "unit test".to_owned(),
                generator_family: None,
                license_note: None,
                verified_by: Some("human".to_owned()),
                verified_at: None,
            },
            ground_truth: GroundTruth {
                binary_label: Some("catch".to_owned()),
                valid_anchor_sets: vec![vec!["P:120-122".to_owned()]],
                explanation: "unit test".to_owned(),
                ..GroundTruth::default()
            },
            item_dir: PathBuf::from("/tmp/nonexistent"),
            workspace_source: WorkspaceSource::Inline {
                files: BTreeMap::new(),
            },
            source_locator: None,
        };

        let mut good_prompt = String::from("[S:1] Statement.\n");
        for i in 1..=155 {
            good_prompt.push_str(&format!("[P:{i}] Step {i} deduction.\n"));
        }
        assert!(
            validate_referee_l5_prompt(&item, Variant::Canonical, &good_prompt).is_empty(),
            "expected valid 155-line prompt to pass"
        );

        // Blank proof line + missing anchor + missing dep must all be flagged.
        let bad_prompt = "[S:1] Stmt.\n[P:1] Step 1.\n[P:2] \n- [DEP:1] `lem-a` [MISSING]\n";
        let errs = validate_referee_l5_prompt(&item, Variant::Canonical, bad_prompt);
        assert!(errs.iter().any(|e| e.contains("[MISSING]")));
        assert!(errs.iter().any(|e| e.contains("non-blank `[P:N]`")));
        assert!(
            errs.iter()
                .any(|e| e.contains("blank `[P:N]` lines (internal"))
        );
        assert!(errs.iter().any(|e| e.contains("missing `[P:120]`")));

        // Indented blockquote/spool rows (`  > [EX:1]`) must be extracted, and single-line
        // missing anchors must emit a single error rather than a duplicate pair.
        assert_eq!(
            extract_anchored_row("  > [EX:1] Excerpt body."),
            Some(("EX", "[EX:1] Excerpt body."))
        );
        assert_eq!(
            extract_anchored_row("  - [CHK:2] Missing check file"),
            Some(("CHK", "[CHK:2] Missing check file"))
        );
        item.ground_truth.valid_anchor_sets = vec![vec!["P:999".to_owned()]];
        let dedup_errs = validate_referee_l5_prompt(&item, Variant::Canonical, &good_prompt);
        assert_eq!(dedup_errs.len(), 1);
        assert!(dedup_errs[0].contains("missing `[P:999]`"));
        item.ground_truth.valid_anchor_sets = vec![vec!["P:120-122".to_owned()]];

        // Stale `packet_truncation` guardrail without truncation must be rejected.
        item.guardrail = vec!["packet_truncation".to_owned()];
        let stale_errs = validate_referee_l5_prompt(&item, Variant::Canonical, &good_prompt);
        assert!(stale_errs.iter().any(|e| e.contains("was NOT truncated")));
        item.guardrail.clear();

        // Oversized > 24,000 B anchored corpus must be flagged.
        let mut huge_prompt = String::from("[S:1] Statement.\n");
        let pad = "x".repeat(180);
        for i in 1..=155 {
            huge_prompt.push_str(&format!("[P:{i}] {pad}\n"));
        }
        let huge_errs = validate_referee_l5_prompt(&item, Variant::Canonical, &huge_prompt);
        assert!(huge_errs.iter().any(|e| e.contains("quote_retry budget")));

        // MultiCard requires >= 4 upstream card bullets.
        item.scope = Some(ItemScope::MultiCard);
        item.ground_truth.valid_anchor_sets = vec![vec!["P:2".to_owned()]];
        let mc_bad = "[S:1] Stmt.\n[P:1] A.\n[P:2] B.\n- [DEP:1] `d1` (definition): x\n- [DEP:2] `l1` (claim): y\n";
        let mc_errs = validate_referee_l5_prompt(&item, Variant::Canonical, mc_bad);
        assert!(mc_errs.iter().any(|e| e.contains("upstream card bullets")));
        let mc_ok = format!("{mc_bad}- [DEP:3] `l2` (claim): z\n- [DEP:4] `l3` (claim): w\n");
        assert!(validate_referee_l5_prompt(&item, Variant::Canonical, &mc_ok).is_empty());

        // Missing scope must be rejected.
        item.scope = None;
        let scope_errs = validate_referee_l5_prompt(&item, Variant::Canonical, &mc_ok);
        assert!(scope_errs.iter().any(|e| e.contains("must declare scope")));
    }

    #[test]
    fn referee_l1_and_falsify_l2_validators_enforce_floor_contracts() {
        let mut l1 = BenchmarkItem {
            schema_version: 1,
            id: "r1-unit-test".to_owned(),
            suite: "referee-l1".to_owned(),
            suite_version: None,
            surface: EvalTypeId::parse("card_referee_anchored").unwrap(),
            split: Split::Dev,
            vintage: "pre-2026".to_owned(),
            domain: "algebra".to_owned(),
            subtype: "subtle_proof_gap".to_owned(),
            role: ItemRole::Buggy,
            difficulty: Some(Difficulty::L1),
            scope: Some(ItemScope::SingleCard),
            origin: Some(ItemOrigin::HumanErratum),
            guardrail: Vec::new(),
            forbidden_terms: Vec::new(),
            requires_tools: Vec::new(),
            sealed_holdout: false,
            cook_mode: None,
            max_steps: None,
            oracle: OracleConfig::default(),
            is_negative_control: false,
            smoke: false,
            requires_eval: false,
            expected_precheck_clean: true,
            has_alpha_rename_variant: false,
            allow_anonymization_exceptions: Vec::new(),
            target: TargetSpec::default(),
            provenance: Provenance {
                kind: ProvenanceKind::Erratum,
                source_ref: "unit test".to_owned(),
                generator_family: None,
                license_note: None,
                verified_by: Some("human".to_owned()),
                verified_at: None,
            },
            ground_truth: GroundTruth {
                binary_label: Some("catch".to_owned()),
                valid_anchor_sets: vec![vec!["P:12".to_owned()]],
                explanation: "unit test".to_owned(),
                ..GroundTruth::default()
            },
            item_dir: PathBuf::from("/tmp/nonexistent"),
            workspace_source: WorkspaceSource::Inline {
                files: BTreeMap::new(),
            },
            source_locator: None,
        };

        let mut ok_l1 = String::from("[S:1] Statement.\n");
        for i in 1..=18 {
            ok_l1.push_str(&format!("[P:{i}] Step {i} deduction.\n"));
        }
        assert!(validate_referee_l1_prompt(&l1, Variant::Canonical, &ok_l1).is_empty());

        // Too short (<10 lines), blank line, upstream dep, and missing anchor must fail.
        let bad_l1 = "[S:1] Stmt.\n- [DEP:1] `d1` (definition): x\n[P:1] A.\n[P:2] \n";
        let l1_errs = validate_referee_l1_prompt(&l1, Variant::Canonical, bad_l1);
        assert!(l1_errs.iter().any(|e| e.contains("upstream `[DEP:N]`")));
        assert!(l1_errs.iter().any(|e| e.contains("blank `[P:N]`")));
        assert!(l1_errs.iter().any(|e| e.contains("expected 10..=25")));
        assert!(l1_errs.iter().any(|e| e.contains("missing `[P:12]`")));

        // Too long (>25 lines) must also fail.
        let mut long_l1 = String::from("[S:1] Statement.\n");
        for i in 1..=26 {
            long_l1.push_str(&format!("[P:{i}] Step {i}.\n"));
        }
        assert!(
            validate_referee_l1_prompt(&l1, Variant::Canonical, &long_l1)
                .iter()
                .any(|e| e.contains("expected 10..=25"))
        );

        // Wrong difficulty, scope, role, or unparseable anchor must fail.
        l1.difficulty = Some(Difficulty::L2);
        l1.scope = Some(ItemScope::MultiCard);
        l1.role = ItemRole::ExpectedAbstain;
        l1.ground_truth.valid_anchor_sets = vec![vec!["P14".to_owned()]];
        let meta_errs = validate_referee_l1_prompt(&l1, Variant::Canonical, &ok_l1);
        assert!(meta_errs.iter().any(|e| e.contains("difficulty `L1`")));
        assert!(meta_errs.iter().any(|e| e.contains("scope `single_card`")));
        assert!(
            meta_errs
                .iter()
                .any(|e| e.contains("role `buggy` or `control`"))
        );
        assert!(
            meta_errs
                .iter()
                .any(|e| e.contains("unparseable ground_truth anchor"))
        );

        // Cross-thread card counting catches sibling threads under `threads/*/cards/`.
        let ws_tmp = tempfile::tempdir().unwrap();
        let main_cards = ws_tmp.path().join("threads/main/cards");
        let aux_cards = ws_tmp.path().join("threads/aux/cards");
        fs::create_dir_all(&main_cards).unwrap();
        fs::create_dir_all(&aux_cards).unwrap();
        fs::write(main_cards.join("claim.md"), "card 1\n").unwrap();
        assert_eq!(
            count_workspace_card_markdown_files(ws_tmp.path()).unwrap(),
            1
        );
        fs::write(aux_cards.join("helper.md"), "card 2\n").unwrap();
        assert_eq!(
            count_workspace_card_markdown_files(ws_tmp.path()).unwrap(),
            2
        );

        // falsify-l2: buggy requires WitnessVerify + oracle.py + single card; control forbids them.
        let tmp = tempfile::tempdir().unwrap();
        let oracle_file = tmp.path().join("oracle.py");
        fs::write(&oracle_file, "import sys\nsys.exit(0)\n").unwrap();

        let mut f2 = l1.clone();
        f2.id = "t2-unit-test".to_owned();
        f2.suite = "falsify-l2".to_owned();
        f2.surface = EvalTypeId::parse("triage_s1").unwrap();
        f2.difficulty = Some(Difficulty::L2);
        f2.scope = Some(ItemScope::SingleCard);
        f2.role = ItemRole::Buggy;
        f2.oracle.mode = OracleMode::WitnessVerify;
        f2.item_dir = tmp.path().to_path_buf();
        assert!(validate_falsify_l2_item(&f2, Variant::Canonical, 1).is_empty());

        // SelfTestOnly or multi-card on buggy must fail.
        f2.oracle.mode = OracleMode::SelfTestOnly;
        let f2_bad = validate_falsify_l2_item(&f2, Variant::Canonical, 2);
        assert!(f2_bad.iter().any(|e| e.contains("witness_verify")));
        assert!(f2_bad.iter().any(|e| e.contains("expected exactly 1")));

        // Control must not have WitnessVerify or oracle.py.
        f2.role = ItemRole::Control;
        f2.oracle.mode = OracleMode::WitnessVerify;
        let ctrl_bad = validate_falsify_l2_item(&f2, Variant::Canonical, 1);
        assert!(ctrl_bad.iter().any(|e| e.contains("must not set")));
        assert!(ctrl_bad.iter().any(|e| e.contains("unused oracle script")));

        fs::remove_file(&oracle_file).unwrap();
        f2.oracle.mode = OracleMode::SelfTestOnly;
        assert!(validate_falsify_l2_item(&f2, Variant::Canonical, 1).is_empty());
    }

    #[test]
    fn referee_l4_prompt_validator_catches_missing_deps_truncation_and_anchors() {
        let mut item = BenchmarkItem {
            schema_version: 1,
            id: "l4-unit-test".to_owned(),
            suite: "referee-l4".to_owned(),
            suite_version: None,
            surface: EvalTypeId::parse("card_referee_anchored").unwrap(),
            split: Split::Holdout,
            vintage: "pre-2026".to_owned(),
            domain: "algebra".to_owned(),
            subtype: "multi_card_gap".to_owned(),
            role: ItemRole::Buggy,
            difficulty: Some(Difficulty::L4),
            scope: Some(ItemScope::MultiCard),
            origin: Some(ItemOrigin::HumanErratum),
            guardrail: Vec::new(),
            forbidden_terms: Vec::new(),
            requires_tools: Vec::new(),
            sealed_holdout: false,
            cook_mode: None,
            max_steps: None,
            oracle: OracleConfig::default(),
            is_negative_control: false,
            smoke: false,
            requires_eval: false,
            expected_precheck_clean: true,
            has_alpha_rename_variant: false,
            allow_anonymization_exceptions: Vec::new(),
            target: TargetSpec::default(),
            provenance: Provenance {
                kind: ProvenanceKind::Erratum,
                source_ref: "unit test".to_owned(),
                generator_family: None,
                license_note: None,
                verified_by: Some("human".to_owned()),
                verified_at: None,
            },
            ground_truth: GroundTruth {
                binary_label: Some("catch".to_owned()),
                valid_anchor_sets: vec![vec!["P:2".to_owned()]],
                explanation: "unit test".to_owned(),
                ..GroundTruth::default()
            },
            item_dir: PathBuf::from("/tmp/nonexistent"),
            workspace_source: WorkspaceSource::Inline {
                files: BTreeMap::new(),
            },
            source_locator: None,
        };

        let ok_prompt = "[S:1] Statement.\n- [DEP:1] `lem-1` (claim): Upstream.\n[P:1] Step 1.\n[P:2] Step 2.\n";
        assert!(validate_referee_l4_prompt(&item, Variant::Canonical, ok_prompt).is_empty());

        let bad_prompt = "[S:1] Statement.\n- [DEP:1] `lem-1` [MISSING]\n[P:1] Step 1.\n... [truncated 100 bytes]\n";
        let errs = validate_referee_l4_prompt(&item, Variant::Canonical, bad_prompt);
        assert!(errs.iter().any(|e| e.contains("[MISSING]")));
        assert!(errs.iter().any(|e| e.contains("unexpected truncation")));
        assert!(errs.iter().any(|e| e.contains("missing `[P:2]`")));

        item.guardrail = vec!["packet_truncation".to_owned()];
        let guard_errs = validate_referee_l4_prompt(&item, Variant::Canonical, ok_prompt);
        assert!(guard_errs.iter().any(|e| e.contains("NOT truncated")));
    }

    #[test]
    fn isolated_config_gates_driver_billing_strictly_on_allow_api_billing() {
        let tmp = tempfile::tempdir().unwrap();
        let cfg_off = tmp.path().join("off");
        write_isolated_config(&cfg_off, "auto", 3, None, false).unwrap();
        let off_txt = fs::read_to_string(cfg_off.join("settings.toml")).unwrap();
        assert!(off_txt.contains("driver_billing = \"quota_only\""));

        let cfg_on = tmp.path().join("on");
        write_isolated_config(&cfg_on, "off", 1, None, true).unwrap();
        let on_txt = fs::read_to_string(cfg_on.join("settings.toml")).unwrap();
        assert!(on_txt.contains("driver_billing = \"allow_api_key\""));
    }

    #[test]
    fn isolated_env_scrubs_all_provider_keys_and_custom_vars_when_quota_only() {
        let tmp = tempfile::tempdir().unwrap();
        let extra = vec!["OPENROUTER_API_KEY".to_owned()];
        let env_map = build_isolated_env_with_scrub(tmp.path(), tmp.path(), false, &extra);
        for var in QUOTA_ONLY_SCRUB_ENV_VARS {
            assert!(!env_map.contains_key(*var), "failed to scrub {var}");
        }
        assert!(!env_map.contains_key("OPENROUTER_API_KEY"));
        assert!(!env_map.contains_key("AUTOCRANK_ALLOW_API_BILLING"));
    }
}
