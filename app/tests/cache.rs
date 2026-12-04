//! Cached values in what `tomet-convert` writes: the expression text is left
//! on a miss, and the cached value is written on a hit.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin_path() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tomet-convert"))
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_cache_entry(base_dir: &Path, kind: &str, key: &str, value_cotomet: &str) {
    let path = base_dir.join(tomet_cache::entry_rel_path(kind, key));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        format!("::kind(cache)\n\nkey: {key:?}\nvalue: {value_cotomet}\n"),
    )
    .unwrap();
}

fn run(args: &[&Path], local_cache_dir: &Path, extra: &[&str]) -> Output {
    Command::new(bin_path())
        .args(extra)
        .args(args)
        .env("TOMET_CACHE_DIR", local_cache_dir)
        .output()
        .unwrap()
}

#[test]
fn conversions_leave_misses_and_write_hits() {
    let root = std::env::temp_dir().join(format!("tomet_convert_cache_{}", nanoid::nanoid!()));
    let _guard = TempDirGuard(root.clone());
    fs::create_dir_all(&root).unwrap();

    fs::write(
        root.join("vault.config.tmt"),
        "::kind(config)\n::cache(dir: \".tomet/cache\", local: true)\n",
    )
    .unwrap();
    fs::write(
        root.join("readme.tmt"),
        "::export(type: commonmark, path: \"README.md\")\n\nRev: $cache.command(\"git rev-parse --short HEAD\")\nUser: $cache.command(\"whoami\", local: true)\n",
    )
    .unwrap();

    let local_cache_dir = root.join("external-local-cache");
    let readme = root.join("readme.tmt");

    // 1. Cache miss -> `--to md` leaves the expression text in the output.
    let miss_md = run(&[&readme], &local_cache_dir, &["--to", "md"]);
    assert!(
        miss_md.status.success(),
        "{}",
        String::from_utf8_lossy(&miss_md.stderr)
    );
    let miss_stdout = String::from_utf8_lossy(&miss_md.stdout);
    assert!(
        miss_stdout.contains("$cache.command(\"git rev-parse --short HEAD\")"),
        "{miss_stdout}"
    );

    // 2. Populate both the shared and the local cache.
    write_cache_entry(
        &root.join(".tomet/cache"),
        "command",
        "git rev-parse --short HEAD",
        "\"deadbeef\"",
    );
    write_cache_entry(&local_cache_dir, "command", "whoami", "\"tefla\"");

    // 3. `--to md` writes both cached values.
    let hit_md = run(&[&readme], &local_cache_dir, &["--to", "md"]);
    assert!(
        hit_md.status.success(),
        "{}",
        String::from_utf8_lossy(&hit_md.stderr)
    );
    let hit_stdout = String::from_utf8_lossy(&hit_md.stdout);
    assert!(hit_stdout.contains("Rev: deadbeef"), "{hit_stdout}");
    assert!(hit_stdout.contains("User: tefla"), "{hit_stdout}");

    // 4. Writing the declared outputs writes both cached values to README.md.
    let export_out = run(&[&root], &local_cache_dir, &[]);
    assert!(
        export_out.status.success(),
        "export failed: {}",
        String::from_utf8_lossy(&export_out.stderr)
    );
    let exported_md = fs::read_to_string(root.join("README.md")).unwrap();
    assert!(exported_md.contains("Rev: deadbeef"), "{exported_md}");
    assert!(exported_md.contains("User: tefla"), "{exported_md}");
}
