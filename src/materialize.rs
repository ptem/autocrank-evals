//! Workspace materialization with isolated `AUTOCRANK_CONFIG_DIR` and real `run-check`/`precheck`.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};

use crate::schema::{BenchmarkItem, Surface, Variant, walk_files_sorted};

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
    if !allow_api_billing {
        env_map.remove("ANTHROPIC_API_KEY");
        env_map.remove("GEMINI_API_KEY");
        env_map.remove("GOOGLE_API_KEY");
        env_map.remove("GOOGLE_GEMINI_BASE_URL");
        env_map.remove("OPENAI_API_KEY");
    }
    env_map
}

pub fn write_isolated_config(
    config_dir: &Path,
    eval_mode: &str,
    max_eval_rounds: u32,
    drivers_toml: Option<&str>,
) -> Result<()> {
    fs::create_dir_all(config_dir)
        .with_context(|| format!("create config_dir {}", config_dir.display()))?;
    let settings_body =
        format!("referee_eval = \"{eval_mode}\"\nreferee_eval_max_rounds = {max_eval_rounds}\n");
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

/// Verify that a `triage_s1` target card carries no `## Proof` body and no `proof_file` key.
fn verify_triage_s1_card_proof_free(ws_dir: &Path, thread: &str, claim: &str) -> Result<()> {
    let card_path = ws_dir
        .join("threads")
        .join(thread)
        .join("cards")
        .join(format!("{claim}.md"));
    let text = fs::read_to_string(&card_path)
        .with_context(|| format!("read triage_s1 card {}", card_path.display()))?;
    let (fm, body) = if let Some(rest) = text.strip_prefix("+++\n") {
        rest.split_once("\n+++").unwrap_or(("", &text))
    } else {
        ("", text.as_str())
    };
    for line in fm.lines() {
        let t = line.trim();
        if t.starts_with("proof_file") && t.contains('=') {
            bail!(
                "{}: triage_s1 card must not declare `proof_file`",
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
                "{}: triage_s1 card must have an empty `## Proof` section (found: {t:?})",
                card_path.display()
            );
        }
    }
    Ok(())
}

/// Materialize an anonymized throwaway workspace with real git commits and `run-check` receipts.
pub fn materialize_item(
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
    )?;
    let env_map = build_isolated_env(&config_dir, &spool_dir, opts.allow_api_billing);

    run_git(&ws_dir, &["init", "-q", "-b", "main"])?;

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

    overlay_tree(&item.workspace_dir(), &ws_dir)?;
    if opts.variant == Variant::AlphaRename {
        let alpha_dir = item.alpha_rename_dir();
        if !alpha_dir.is_dir() {
            bail!("item {} has no variant_alpha_rename/ directory", item.id);
        }
        overlay_tree(&alpha_dir, &ws_dir)?;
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

    // Verify deterministic precheck state upfront.
    let mut precheck_ok = true;
    let mut precheck_stdout = String::new();
    let mut precheck_stderr = String::new();

    match item.surface {
        Surface::CardReferee => {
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
            let args = vec![
                "--root".to_owned(),
                ws_dir.to_string_lossy().into_owned(),
                "referee".to_owned(),
                "precheck".to_owned(),
                thread.to_owned(),
                claim.to_owned(),
            ];
            let res = run_command_capture(opts.autocrank_bin, &args, None, Some(&env_map), None)?;
            precheck_ok = res.exit_code == Some(0);
            precheck_stdout = res.stdout;
            precheck_stderr = res.stderr;
        }
        Surface::SeamAudit => {
            let slug = item
                .target
                .slug
                .as_deref()
                .ok_or_else(|| anyhow!("{}: target.slug required", item.id))?;
            let mut args = vec![
                "--root".to_owned(),
                ws_dir.to_string_lossy().into_owned(),
                "manuscript".to_owned(),
                "precheck".to_owned(),
                slug.to_owned(),
            ];
            if let Some(path) = &item.target.path {
                args.push(path.clone());
            }
            let res = run_command_capture(opts.autocrank_bin, &args, None, Some(&env_map), None)?;
            precheck_ok = res.exit_code == Some(0);
            precheck_stdout = res.stdout;
            precheck_stderr = res.stderr;
        }
        Surface::TriageS1 => {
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
            verify_triage_s1_card_proof_free(&ws_dir, thread, claim)?;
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
            let pre_args = vec![
                "--root".to_owned(),
                ws_dir.to_string_lossy().into_owned(),
                "triage".to_owned(),
                "falsify".to_owned(),
                thread.to_owned(),
                claim.to_owned(),
                "--precheck".to_owned(),
            ];
            let res =
                run_command_capture(opts.autocrank_bin, &pre_args, None, Some(&env_map), None)?;
            precheck_ok = res.exit_code == Some(0);
            precheck_stdout = res.stdout;
            precheck_stderr = res.stderr;
        }
        _ => {}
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
