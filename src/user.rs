//! User/locale/hostname configuration model.

/// Locale configuration.
#[derive(Debug, Clone)]
pub struct LocaleConfig {
    /// Locale (e.g. `en_US.UTF-8`).
    pub locale: String,
    /// Keyboard layout (e.g. `us`).
    pub keymap: String,
    /// Timezone (e.g. `America/New_York`).
    pub timezone: String,
    /// Whether hardware clock is UTC.
    pub hwclock_utc: bool,
}

impl Default for LocaleConfig {
    fn default() -> Self {
        Self {
            locale: "en_US.UTF-8".into(),
            keymap: "us".into(),
            timezone: "UTC".into(),
            hwclock_utc: true,
        }
    }
}

/// A user account to create.
#[derive(Debug, Clone)]
pub struct UserAccount {
    /// Username.
    pub name: String,
    /// UID (0 for root).
    pub uid: u32,
    /// Primary group.
    pub group: String,
    /// GID.
    pub gid: u32,
    /// Home directory.
    pub home: String,
    /// Login shell.
    pub shell: String,
    /// Whether user has sudo.
    pub sudo: bool,
}

impl UserAccount {
    /// Root account.
    pub fn root(_password_hash: &str) -> Self {
        Self {
            name: "root".into(),
            uid: 0,
            group: "root".into(),
            gid: 0,
            home: "/root".into(),
            shell: "/usr/bin/bash".into(),
            sudo: false,
        }
    }

    /// Regular user (first user gets UID 1000).
    pub fn user(name: impl Into<String>, group: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            uid: 1000,
            group: group.into(),
            gid: 1000,
            home: String::new(), // set to /home/<name>
            shell: "/usr/bin/bash".into(),
            sudo: true,
        }
    }
}

/// Generate /etc/passwd entries.
pub fn generate_passwd_entries(users: &[UserAccount]) -> Vec<String> {
    users
        .iter()
        .map(|u| {
            let home = if u.home.is_empty() && u.uid != 0 {
                format!("/home/{}", u.name)
            } else {
                u.home.clone()
            };
            format!(
                "{}:x:{}:{}:{}:{}:{}",
                u.name, u.uid, u.gid, u.name, home, u.shell
            )
        })
        .collect()
}

/// Generate /etc/group entries.
pub fn generate_group_entries(users: &[UserAccount]) -> Vec<String> {
    users
        .iter()
        .map(|u| format!("{}:x:{}:", u.group, u.gid))
        .collect()
}

/// Generate /etc/locale.conf content.
pub fn locale_conf(locale: &LocaleConfig) -> String {
    format!("LANG={}\nLC_TIME={}\n", locale.locale, locale.locale)
}

/// Generate /etc/vconsole.conf content.
pub fn vconsole_conf(keymap: &str) -> String {
    format!("KEYMAP={}\n", keymap)
}

/// Generate /etc/hostname content.
pub fn hostname_file(hostname: &str) -> String {
    format!("{}\n", hostname)
}

/// Generate /etc/fstab entries for a disk layout.
pub fn fstab_entries(layout: &crate::disk::DiskLayout) -> Vec<String> {
    let mut entries = Vec::new();
    for p in &layout.partitions {
        if let Some(mp) = &p.mount_point {
            let target = if mp == "/" {
                "/".to_string()
            } else {
                mp.clone()
            };
            let fs_type = match p.fs {
                crate::disk::Filesystem::Fat32 => "vfat",
                crate::disk::Filesystem::Ext4 => "ext4",
                crate::disk::Filesystem::Btrfs => "btrfs",
                crate::disk::Filesystem::Xfs => "xfs",
                crate::disk::Filesystem::Swap => "swap",
                crate::disk::Filesystem::LvmPv => "lvm",
            };
            let opts = if p.fs == crate::disk::Filesystem::Swap {
                "defaults".to_string()
            } else {
                p.fs.mount_opts().to_string()
            };
            let dump_pass = if target == "/" { "1 1" } else { "0 0" };
            entries.push(format!(
                "UUID=PLACEHOLDER {} {} {} {}",
                target, fs_type, opts, dump_pass
            ));
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_passwd_entries() {
        let users = vec![
            UserAccount::root("hash"),
            UserAccount::user("alice", "alice"),
        ];
        let entries = generate_passwd_entries(&users);
        assert_eq!(entries.len(), 2);
        assert!(entries[0].starts_with("root:x:0:0:"));
        assert!(entries[1].contains("/home/alice"));
    }

    #[test]
    fn test_locale_conf() {
        let c = LocaleConfig::default();
        let s = locale_conf(&c);
        assert!(s.contains("LANG=en_US.UTF-8"));
    }
}
