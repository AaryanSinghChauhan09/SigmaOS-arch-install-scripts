//! SigmaOS-arch-install-scripts component.
//!
//! Rust implementation of `archlinux/arch-install-scripts`: the guided
//! Arch Linux installer (archinstall + install scripts).
//!
//! This port implements the install-planning domain model: disk layout
//! (partitions, filesystems, mount points), pacstrap package selection,
//! user/locale/hostname configuration, mirrorlist generation, and the
//! ordered install steps — the logic upstream's archinstall computes.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod disk;
pub mod error;
pub mod install;
pub mod user;

pub use disk::{mount_plan, DiskLayout, Filesystem, Partition, PartitionTable};
pub use error::InstallError;
pub use install::{
    mirrorlist, pacstrap_cmd, plan_install, InstallConfig, InstallPlan, InstallStep,
};
pub use user::{
    fstab_entries, generate_group_entries, generate_passwd_entries, hostname_file, locale_conf,
    vconsole_conf, LocaleConfig, UserAccount,
};
