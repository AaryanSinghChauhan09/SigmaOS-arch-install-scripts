//! Integration tests for sigmaos-arch-install-scripts.

use sigmaos_arch_install_scripts::*;

#[test]
fn test_uefi_install_plan() {
    let cfg = InstallConfig {
        hostname: "sigmaos".into(),
        ..Default::default()
    };
    // No disks → error (default has none).
    assert!(plan_install(&cfg).is_err());
}

#[test]
fn test_user_config_gen() {
    let users = vec![UserAccount::root("x"), UserAccount::user("bob", "bob")];
    let pw = generate_passwd_entries(&users);
    assert!(pw.iter().any(|l| l.contains("bob")));
    let lc = LocaleConfig::default();
    assert!(locale_conf(&lc).contains("LANG="));
}

#[test]
fn test_mirrorlist() {
    let ml = mirrorlist("DE");
    assert!(ml.contains("de.mirror.pkgbuild.com"));
}
