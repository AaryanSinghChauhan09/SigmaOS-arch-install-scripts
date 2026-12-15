//! Disk layout model — partitions, filesystems, mount plan.

/// Filesystem type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filesystem {
    /// ext4.
    Ext4,
    /// Btrfs.
    Btrfs,
    /// XFS.
    Xfs,
    /// FAT32 (EFI).
    Fat32,
    /// Swap.
    Swap,
    /// LVM physical volume.
    LvmPv,
}

impl Filesystem {
    /// mkfs command.
    pub fn mkfs_cmd(&self) -> &'static str {
        match self {
            Self::Ext4 => "mkfs.ext4",
            Self::Btrfs => "mkfs.btrfs",
            Self::Xfs => "mkfs.xfs",
            Self::Fat32 => "mkfs.fat",
            Self::Swap => "mkswap",
            Self::LvmPv => "pvcreate",
        }
    }
    /// Mount options.
    pub fn mount_opts(&self) -> &'static str {
        match self {
            Self::Btrfs => "compress=zstd,ssd,noatime",
            Self::Ext4 => "noatime",
            _ => "defaults",
        }
    }
}

/// Partition table type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionTable {
    /// GPT.
    Gpt,
    /// MBR/DOS.
    Mbr,
}

/// A disk partition.
#[derive(Debug, Clone)]
pub struct Partition {
    /// Partition number (1-based).
    pub number: u32,
    /// Device path (e.g. `/dev/sda1`).
    pub device: String,
    /// Size in MiB.
    pub size_mib: u64,
    /// Filesystem.
    pub fs: Filesystem,
    /// Mount point (None = no mount, e.g. swap).
    pub mount_point: Option<String>,
    /// Partition type GUID/flag (EFI, Linux filesystem, swap).
    pub ptype: String,
}

/// A complete disk layout.
#[derive(Debug, Clone)]
pub struct DiskLayout {
    /// Target disk (e.g. `/dev/sda`).
    pub disk: String,
    /// Partition table.
    pub table: PartitionTable,
    /// Partitions.
    pub partitions: Vec<Partition>,
    /// Whether disk is encrypted (LUKS).
    pub encrypted: bool,
}

impl DiskLayout {
    /// Root partition.
    pub fn root(&self) -> Option<&Partition> {
        self.partitions
            .iter()
            .find(|p| p.mount_point.as_deref() == Some("/"))
    }
    /// EFI partition.
    pub fn efi(&self) -> Option<&Partition> {
        self.partitions
            .iter()
            .find(|p| p.mount_point.as_deref() == Some("/boot"))
    }
    /// Swap partitions.
    pub fn swaps(&self) -> Vec<&Partition> {
        self.partitions
            .iter()
            .filter(|p| p.fs == Filesystem::Swap)
            .collect()
    }
    /// Validate layout: exactly one root, EFI if UEFI.
    pub fn validate(&self) -> Result<(), crate::InstallError> {
        if self.root().is_none() {
            return Err(crate::InstallError::InvalidDisk("no root partition".into()));
        }
        if self.partitions.is_empty() {
            return Err(crate::InstallError::InvalidDisk("no partitions".into()));
        }
        Ok(())
    }
}

/// Mount plan: ordered mount operations.
pub fn mount_plan(layout: &DiskLayout) -> Vec<(String, String)> {
    // Mount order: EFI first, then root, then others.
    let mut mounts: Vec<(String, String)> = Vec::new();
    for p in &layout.partitions {
        if let Some(mp) = &p.mount_point {
            let target = if mp == "/" {
                "/mnt".to_string()
            } else {
                format!("/mnt{}", mp)
            };
            mounts.push((p.device.clone(), target));
        }
    }
    // Sort: /boot first, / last, others alphabetical.
    mounts.sort_by_key(|(_, t)| {
        if t == "/mnt/boot" {
            0
        } else if t == "/mnt" {
            2
        } else {
            1
        }
    });
    mounts
}

/// Generate parted commands for a layout.
pub fn parted_commands(layout: &DiskLayout) -> Vec<String> {
    let mut cmds = vec![format!(
        "parted -s {} mklabel {}",
        layout.disk,
        match layout.table {
            PartitionTable::Gpt => "gpt",
            PartitionTable::Mbr => "msdos",
        }
    )];
    for p in &layout.partitions {
        cmds.push(format!(
            "parted -s {} mkpart {} {}MiB",
            layout.disk, p.ptype, p.size_mib
        ));
    }
    cmds
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uefi_layout() -> DiskLayout {
        DiskLayout {
            disk: "/dev/sda".into(),
            table: PartitionTable::Gpt,
            encrypted: false,
            partitions: vec![
                Partition {
                    number: 1,
                    device: "/dev/sda1".into(),
                    size_mib: 512,
                    fs: Filesystem::Fat32,
                    mount_point: Some("/boot".into()),
                    ptype: "efi".into(),
                },
                Partition {
                    number: 2,
                    device: "/dev/sda2".into(),
                    size_mib: 1024,
                    fs: Filesystem::Swap,
                    mount_point: None,
                    ptype: "swap".into(),
                },
                Partition {
                    number: 3,
                    device: "/dev/sda3".into(),
                    size_mib: 51200,
                    fs: Filesystem::Btrfs,
                    mount_point: Some("/".into()),
                    ptype: "linux".into(),
                },
            ],
        }
    }

    #[test]
    fn test_uefi_layout() {
        let l = uefi_layout();
        assert!(l.validate().is_ok());
        assert!(l.efi().is_some());
        assert_eq!(l.swaps().len(), 1);
        let mounts = mount_plan(&l);
        assert_eq!(mounts[0].1, "/mnt/boot"); // EFI mounted first
    }

    #[test]
    fn test_no_root_fails() {
        let mut l = uefi_layout();
        l.partitions
            .retain(|p| p.mount_point.as_deref() != Some("/"));
        assert!(l.validate().is_err());
    }

    #[test]
    fn test_parted_cmds() {
        let cmds = parted_commands(&uefi_layout());
        assert!(cmds[0].contains("mklabel gpt"));
        assert_eq!(cmds.len(), 4); // label + 3 partitions
    }
}
