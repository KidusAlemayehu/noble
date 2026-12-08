use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "noble-pkg-test-{label}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn install_preserves_existing_config_sets_permissions_and_uninstall_is_safe() {
    let tmp = TempDir::new("lifecycle");
    let fake_home = tmp.path().join("home");
    let fake_xdg = tmp.path().join("xdg");
    let bin_dir = fake_home.join(".local/bin");
    fs::create_dir_all(&fake_home).unwrap();

    let root = repo_root();
    let bin_path = env!("CARGO_BIN_EXE_noble");
    let install_sh = root.join("packaging/install.sh");
    let uninstall_sh = root.join("packaging/uninstall.sh");

    // 1. Fresh install with invalid XDG_CONFIG_HOME falls back to ~/.config
    let out = Command::new(&install_sh)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", &fake_home)
        .env("XDG_CONFIG_HOME", "relative/bad/path")
        .args(["--binary", bin_path, "--bin-dir"])
        .arg(&bin_dir)
        .arg("--with-argos")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "install failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let conf_path = fake_home.join(".config/environment.d/60-noble.conf");
    let installed_bin = bin_dir.join("noble");
    let argos_script = fake_home.join(".config/argos/noble.1m.sh");
    let gnome_ext = fake_home.join(".local/share/gnome-shell/extensions/noble@iamkidus.et/extension.js");
    assert!(conf_path.exists());
    assert!(installed_bin.exists());
    assert!(argos_script.exists());
    assert!(gnome_ext.exists());

    // Executable permissions check
    assert_ne!(
        fs::metadata(&installed_bin).unwrap().permissions().mode() & 0o111,
        0
    );
    assert_ne!(
        fs::metadata(&argos_script).unwrap().permissions().mode() & 0o111,
        0
    );

    // 2. Modify user config, re-run install (upgrade): must NOT overwrite user config
    let custom_conf = "# Custom\nNOBLE_LOCALE=en\n";
    fs::write(&conf_path, custom_conf).unwrap();
    let upgrade = Command::new(&install_sh)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", &fake_home)
        .args(["--binary", bin_path, "--bin-dir"])
        .arg(&bin_dir)
        .output()
        .unwrap();
    assert!(upgrade.status.success());
    assert_eq!(fs::read_to_string(&conf_path).unwrap(), custom_conf);

    // 3. Uninstall preserves config by default
    let uninst = Command::new(&uninstall_sh)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", &fake_home)
        .args(["--bin-dir"])
        .arg(&bin_dir)
        .output()
        .unwrap();
    assert!(uninst.status.success());
    assert!(!installed_bin.exists());
    assert!(!argos_script.exists());
    assert!(!gnome_ext.exists());
    assert!(conf_path.exists());

    // 4. Uninstall --purge-config removes verified Noble config
    let purge = Command::new(&uninstall_sh)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", &fake_home)
        .args(["--bin-dir"])
        .arg(&bin_dir)
        .arg("--purge-config")
        .output()
        .unwrap();
    assert!(purge.status.success());
    assert!(!conf_path.exists());

    // 5. Explicit valid XDG_CONFIG_HOME is honored, and non-Noble file is NOT purged
    fs::create_dir_all(fake_xdg.join("environment.d")).unwrap();
    let foreign_conf = fake_xdg.join("environment.d/60-noble.conf");
    fs::write(&foreign_conf, "UNRELATED_VAR=1\n").unwrap();
    let refuse = Command::new(&uninstall_sh)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", &fake_home)
        .env("XDG_CONFIG_HOME", &fake_xdg)
        .arg("--purge-config")
        .output()
        .unwrap();
    assert!(!refuse.status.success());
    assert!(foreign_conf.exists());
}
