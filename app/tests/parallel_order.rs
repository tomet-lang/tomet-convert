//! `tomet-convert --check` prints the same thing on every run, whatever order
//! its parallel work finishes in, and with a jobserver handed down.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin_path() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tomet-convert"))
}

#[cfg(unix)]
fn is_running_as_root() -> bool {
    unsafe extern "C" {
        fn geteuid() -> u32;
    }
    unsafe { geteuid() == 0 }
}

#[cfg(not(unix))]
fn is_running_as_root() -> bool {
    false
}

struct TempVaultGuard {
    path: PathBuf,
    unreadable_files: Vec<PathBuf>,
}

impl Drop for TempVaultGuard {
    fn drop(&mut self) {
        for file in &self.unreadable_files {
            if let Ok(meta) = fs::metadata(file) {
                let mut perms = meta.permissions();
                perms.set_mode(0o644);
                let _ = fs::set_permissions(file, perms);
            }
        }
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn setup_vault(name: &str) -> TempVaultGuard {
    let root = std::env::temp_dir().join(format!(
        "{name}_{}_{}",
        std::process::id(),
        nanoid::nanoid!()
    ));
    let mut guard = TempVaultGuard {
        path: root.clone(),
        unreadable_files: Vec::new(),
    };
    fs::create_dir_all(&root).unwrap();

    let running_root = is_running_as_root();
    if running_root {
        eprintln!("Skipping unreadable files: running as root (chmod 000 is ignored)");
    }

    for suffix in ["a", "b", "c"] {
        fs::write(
            root.join(format!("01-clean-{suffix}.tmt")),
            format!("# Clean Document {suffix}\n\nThis is a clean document with no errors.\n"),
        )
        .unwrap();
        fs::write(
            root.join(format!("02-parse-err-{suffix}.tmt")),
            format!("# Parse Error {suffix}\n\n@unclosed_{suffix}{{\n"),
        )
        .unwrap();
        fs::write(
            root.join(format!("03-val-err-{suffix}.tmt")),
            format!(
                "@section(id:\"entries_{suffix}\")[\n  @heading[ Disallowed {suffix} ]\n]::rule(allow:(card))\n"
            ),
        )
        .unwrap();
        fs::write(
            root.join(format!("04-warn-unresolved-{suffix}.tmt")),
            format!("# Warning Document {suffix}\n\nHere is an unresolved expression: $(unknown_id_{suffix}).\n"),
        )
        .unwrap();
        fs::write(
            root.join(format!("05-unformatted-{suffix}.tmt")),
            format!("a_{suffix}  \n\n\n\nb_{suffix}  \n"),
        )
        .unwrap();

        if !running_root {
            let unreadable = root.join(format!("06-unreadable-{suffix}.tmt"));
            fs::write(&unreadable, "").unwrap();
            let mut perms = fs::metadata(&unreadable).unwrap().permissions();
            perms.set_mode(0o000);
            fs::set_permissions(&unreadable, perms).unwrap();
            guard.unreadable_files.push(unreadable);
        }
    }

    guard
}

fn check(vault: &Path) -> Command {
    let mut cmd = Command::new(bin_path());
    cmd.arg("--check").arg(vault);
    cmd
}

fn assert_same(baseline: &Output, current: &Output, what: &str) {
    assert_eq!(
        baseline.status.code(),
        current.status.code(),
        "exit code differed {what}"
    );
    assert_eq!(baseline.stdout, current.stdout, "stdout differed {what}");
    assert_eq!(baseline.stderr, current.stderr, "stderr differed {what}");
}

#[test]
fn check_is_deterministic_over_50_runs() {
    let guard = setup_vault("tomet_convert_parallel");
    let baseline = check(&guard.path).output().unwrap();
    for run_i in 1..50 {
        let current = check(&guard.path).output().unwrap();
        assert_same(&baseline, &current, &format!("on run {run_i}"));
    }
}

#[test]
fn check_prints_the_same_with_a_jobserver() {
    let guard = setup_vault("tomet_convert_jobserver");
    let baseline = check(&guard.path).output().unwrap();

    let client = jobserver_pool::Client::new(1).unwrap();
    let mut cmd = check(&guard.path);
    client.configure(&mut cmd);
    let output = cmd
        .output()
        .expect("failed to run tomet-convert with jobserver");

    assert_same(&baseline, &output, "with a jobserver");
}
