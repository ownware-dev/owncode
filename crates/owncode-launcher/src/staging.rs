//! Per-task immutable input materialization and no-follow directory cleanup.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use owncode_core::{DenialCode, IsolationDenial, SelectedInput};
use sha2::{Digest, Sha256};
use uuid::Uuid;

#[cfg(windows)]
use std::os::windows::fs::MetadataExt;

#[cfg(windows)]
const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x0010;
#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;

/// Isolated directory layout provisioned for a single task under `<state_root>/tasks/<task_id>`.
#[derive(Debug, Clone)]
pub struct TaskStaging {
    root: PathBuf,
    input: PathBuf,
    scratch: PathBuf,
    home: PathBuf,
    meta: PathBuf,
}

impl TaskStaging {
    /// Computes the deterministic staging root path for `task_id` under `state_root`.
    pub fn expected_root(state_root: &Path, task_id: Uuid) -> PathBuf {
        state_root.join("tasks").join(task_id.simple().to_string())
    }

    /// Creates a fresh private, non-reparse, exclusively owned directory tree for `task_id`.
    pub fn create(state_root: &Path, task_id: Uuid) -> io::Result<Self> {
        crate::state_root::ensure_private_state_root(state_root)?;
        let tasks_dir = state_root.join("tasks");
        crate::state_root::ensure_private_subdir(&tasks_dir)?;

        let root = Self::expected_root(state_root, task_id);
        create_exclusive_verified_dir(&root)?;

        let input = root.join("input");
        let scratch = root.join("scratch");
        let home = root.join("home");
        let meta = root.join("meta");

        for sub in [&input, &scratch, &home, &meta] {
            if let Err(err) = create_exclusive_verified_dir(sub) {
                let _ = remove_dir_tree_no_follow(&root);
                return Err(err);
            }
        }

        Ok(Self {
            root,
            input,
            scratch,
            home,
            meta,
        })
    }

    pub fn root_dir(&self) -> &Path {
        &self.root
    }

    pub fn input_dir(&self) -> &Path {
        &self.input
    }

    pub fn scratch_dir(&self) -> &Path {
        &self.scratch
    }

    pub fn home_dir(&self) -> &Path {
        &self.home
    }

    pub fn meta_dir(&self) -> &Path {
        &self.meta
    }

    /// Copies each approved input into `input/<logical_name>` without following symlinks or
    /// reparse points, verifying exact byte count and SHA-256 digest before marking read-only.
    pub fn materialize_inputs(&self, inputs: &[SelectedInput]) -> Result<(), IsolationDenial> {
        verify_existing_dir(&self.input).map_err(|err| {
            IsolationDenial::new(
                DenialCode::UntrustedInput,
                format!("staging input directory failed verification: {err}"),
            )
        })?;

        for input in inputs {
            let source = Path::new(&input.source_path);
            let mut src_file = open_verified_regular_file(source, true).map_err(|err| {
                IsolationDenial::new(
                    DenialCode::UntrustedInput,
                    format!(
                        "failed to open verified regular input {}: {err}",
                        input.logical_name
                    ),
                )
            })?;

            let dest = self.input.join(&input.logical_name);
            let mut dst_file = create_exclusive_file(&dest).map_err(|err| {
                IsolationDenial::new(
                    DenialCode::UntrustedInput,
                    format!(
                        "failed to create staged input {}: {err}",
                        input.logical_name
                    ),
                )
            })?;

            let (copied_bytes, actual_sha256) = copy_and_hash(&mut src_file, &mut dst_file)
                .map_err(|err| {
                    IsolationDenial::new(
                        DenialCode::UntrustedInput,
                        format!("failed to copy input {}: {err}", input.logical_name),
                    )
                })?;

            dst_file.sync_all().map_err(|err| {
                IsolationDenial::new(
                    DenialCode::UntrustedInput,
                    format!("failed to flush staged input {}: {err}", input.logical_name),
                )
            })?;

            if copied_bytes != input.expected_bytes {
                return Err(IsolationDenial::new(
                    DenialCode::UntrustedInput,
                    format!(
                        "input {} byte length mismatch: expected {}, got {copied_bytes}",
                        input.logical_name, input.expected_bytes
                    ),
                ));
            }

            if !actual_sha256.eq_ignore_ascii_case(&input.expected_sha256) {
                return Err(IsolationDenial::new(
                    DenialCode::UntrustedInput,
                    format!(
                        "input {} SHA-256 mismatch: expected {}, got {actual_sha256}",
                        input.logical_name, input.expected_sha256
                    ),
                ));
            }

            let mut perms = dst_file
                .metadata()
                .map_err(|err| {
                    IsolationDenial::new(
                        DenialCode::UntrustedInput,
                        format!("failed to stat staged input {}: {err}", input.logical_name),
                    )
                })?
                .permissions();
            perms.set_readonly(true);
            dst_file.set_permissions(perms).map_err(|err| {
                IsolationDenial::new(
                    DenialCode::UntrustedInput,
                    format!(
                        "failed to mark staged input {} read-only: {err}",
                        input.logical_name
                    ),
                )
            })?;
        }

        Ok(())
    }
}

/// Creates a brand-new directory non-recursively (failing on `AlreadyExists`) and verifies
/// it is non-reparse and owned by the current user.
pub(crate) fn create_exclusive_verified_dir(path: &Path) -> io::Result<()> {
    fs::create_dir(path)?;
    if let Err(err) = verify_existing_dir(path) {
        let _ = fs::remove_dir(path);
        return Err(err);
    }
    Ok(())
}

pub(crate) fn verify_existing_dir(path: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        let _handle = crate::windows::fs_safe::verify_directory_no_reparse_owned(path)?;
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let meta = fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("expected non-symlink directory: {}", path.display()),
            ));
        }
        Ok(())
    }
}

pub(crate) fn open_verified_regular_file(path: &Path, deny_write_share: bool) -> io::Result<File> {
    #[cfg(windows)]
    {
        crate::windows::fs_safe::open_regular_file_no_follow(path, deny_write_share)
    }

    #[cfg(not(windows))]
    {
        let _ = deny_write_share;
        let meta = fs::symlink_metadata(path)?;
        if is_untrusted_link_or_non_regular(&meta) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} is not a regular non-symlink file", path.display()),
            ));
        }
        let file = File::open(path)?;
        let handle_meta = file.metadata()?;
        if is_untrusted_link_or_non_regular(&handle_meta) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} handle is not a regular file", path.display()),
            ));
        }
        Ok(file)
    }
}

pub(crate) fn create_exclusive_file(path: &Path) -> io::Result<File> {
    #[cfg(windows)]
    {
        crate::windows::fs_safe::create_new_file_no_follow(path)
    }

    #[cfg(not(windows))]
    {
        use std::fs::OpenOptions;
        let file = OpenOptions::new().write(true).create_new(true).open(path)?;
        let meta = file.metadata()?;
        if meta.file_type().is_symlink() || !meta.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} is not a regular file", path.display()),
            ));
        }
        Ok(file)
    }
}

/// Opens `path` without following symlinks/reparse points, denies concurrent write sharing,
/// optionally verifies its SHA-256 digest on the open handle, and returns the open `File` so the
/// caller can pin it across `CreateProcessW`.
pub fn open_verified_executable(
    path: &Path,
    expected_sha256: Option<&str>,
) -> Result<File, IsolationDenial> {
    let mut file = open_verified_regular_file(path, true).map_err(|err| {
        IsolationDenial::new(
            DenialCode::UntrustedInput,
            format!(
                "failed to open verified executable {}: {err}",
                path.display()
            ),
        )
    })?;

    if let Some(expected_hex) = expected_sha256 {
        let (_, actual_hex) = hash_reader(&mut file).map_err(|err| {
            IsolationDenial::new(
                DenialCode::UntrustedInput,
                format!("failed to hash executable {}: {err}", path.display()),
            )
        })?;
        if !actual_hex.eq_ignore_ascii_case(expected_hex) {
            return Err(IsolationDenial::new(
                DenialCode::UntrustedInput,
                format!(
                    "executable SHA-256 mismatch for {}: expected {expected_hex}, got {actual_hex}",
                    path.display()
                ),
            ));
        }
    }

    Ok(file)
}

/// Computes the lowercase hex SHA-256 digest of a regular file without following links.
pub fn verify_file_sha256(path: &Path, expected_hex: &str) -> Result<(), IsolationDenial> {
    let _ = open_verified_executable(path, Some(expected_hex))?;
    Ok(())
}

/// Removes a directory tree without ever following symlinks or Windows reparse points.
pub fn remove_dir_tree_no_follow(path: &Path) -> io::Result<()> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err),
    };

    if is_reparse_or_symlink(&meta) {
        return remove_link_entry(path, &meta);
    }

    if !meta.is_dir() {
        clear_readonly_best_effort(path, &meta);
        return fs::remove_file(path);
    }

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let entry_path = entry.path();
        let entry_meta = fs::symlink_metadata(&entry_path)?;
        if is_reparse_or_symlink(&entry_meta) {
            remove_link_entry(&entry_path, &entry_meta)?;
        } else if entry_meta.is_dir() {
            remove_dir_tree_no_follow(&entry_path)?;
        } else {
            clear_readonly_best_effort(&entry_path, &entry_meta);
            fs::remove_file(&entry_path)?;
        }
    }

    clear_readonly_best_effort(path, &meta);
    fs::remove_dir(path)
}

#[cfg(not(windows))]
fn is_untrusted_link_or_non_regular(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink() || !meta.is_file()
}

fn is_reparse_or_symlink(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn remove_link_entry(path: &Path, meta: &fs::Metadata) -> io::Result<()> {
    #[cfg(windows)]
    {
        if (meta.file_attributes() & FILE_ATTRIBUTE_DIRECTORY) != 0 {
            return fs::remove_dir(path);
        }
    }
    #[cfg(not(windows))]
    let _ = meta;

    fs::remove_file(path)
}

#[allow(clippy::permissions_set_readonly_false)]
fn clear_readonly_best_effort(path: &Path, meta: &fs::Metadata) {
    let mut perms = meta.permissions();
    if perms.readonly() {
        perms.set_readonly(false);
        let _ = fs::set_permissions(path, perms);
    }
}

fn copy_and_hash(src: &mut File, dst: &mut File) -> io::Result<(u64, String)> {
    let mut hasher = Sha256::new();
    let mut total: u64 = 0;
    let mut buf = [0u8; 16 * 1024];

    loop {
        let n = src.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let chunk = &buf[..n];
        dst.write_all(chunk)?;
        hasher.update(chunk);
        total = total.saturating_add(n as u64);
    }

    Ok((total, hex_encode(&hasher.finalize())))
}

fn hash_reader(src: &mut File) -> io::Result<(u64, String)> {
    let mut hasher = Sha256::new();
    let mut total: u64 = 0;
    let mut buf = [0u8; 16 * 1024];

    loop {
        let n = src.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total = total.saturating_add(n as u64);
    }

    Ok((total, hex_encode(&hasher.finalize())))
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn sha256_of(bytes: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        hex_encode(&hasher.finalize())
    }

    #[test]
    fn materializes_verified_input_and_makes_copy_readonly() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let src = tmp.path().join("source.txt");
        let payload = b"c\na\nb\n";
        fs::write(&src, payload).unwrap();

        let staging = TaskStaging::create(&state_root, Uuid::new_v4()).unwrap();
        let input = SelectedInput {
            logical_name: "input.txt".to_owned(),
            source_path: src.to_string_lossy().into_owned(),
            expected_sha256: sha256_of(payload),
            expected_bytes: payload.len() as u64,
        };

        staging.materialize_inputs(&[input]).unwrap();
        let staged = staging.input_dir().join("input.txt");
        assert_eq!(fs::read(&staged).unwrap(), payload);
        assert!(fs::metadata(&staged).unwrap().permissions().readonly());

        // Mutating the original source must not alter the independent copy.
        fs::write(&src, b"mutated").unwrap();
        assert_eq!(fs::read(&staged).unwrap(), payload);

        remove_dir_tree_no_follow(staging.root_dir()).unwrap();
        assert!(!staging.root_dir().exists());
    }

    #[test]
    fn rejects_hash_or_length_mismatch() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let src = tmp.path().join("source.txt");
        fs::write(&src, b"hello").unwrap();

        let staging = TaskStaging::create(&state_root, Uuid::new_v4()).unwrap();
        let input = SelectedInput {
            logical_name: "input.txt".to_owned(),
            source_path: src.to_string_lossy().into_owned(),
            expected_sha256: "0".repeat(64),
            expected_bytes: 5,
        };

        let err = staging.materialize_inputs(&[input]).unwrap_err();
        assert_eq!(err.code, DenialCode::UntrustedInput);
    }

    #[test]
    fn duplicate_task_staging_create_fails_and_preserves_residual_data() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let task_id = Uuid::new_v4();
        let first = TaskStaging::create(&state_root, task_id).unwrap();
        let secret = first.scratch_dir().join("old_task_secret.txt");
        fs::write(&secret, b"keep-me").unwrap();

        let err = TaskStaging::create(&state_root, task_id).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&secret).unwrap(), b"keep-me");
    }

    #[cfg(windows)]
    #[test]
    fn rejects_preplanted_ntfs_junction_at_task_root_or_tasks_dir() {
        use std::os::windows::fs::OpenOptionsExt;
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        const CREATE_NO_WINDOW_FLAG: u32 = 0x0800_0000;

        let tmp = tempdir().unwrap();
        let victim = tmp.path().join("external_victim");
        fs::create_dir_all(&victim).unwrap();

        // 1. Pre-planted junction at <state_root>/tasks/<task_id>.
        let state_a = tmp.path().join("state_a");
        crate::state_root::ensure_private_state_root(&state_a).unwrap();
        let tasks_a = state_a.join("tasks");
        crate::state_root::ensure_private_subdir(&tasks_a).unwrap();
        let task_id = Uuid::new_v4();
        let task_junction = tasks_a.join(task_id.simple().to_string());
        let st1 = Command::new("cmd")
            .args([
                "/C",
                "mklink",
                "/J",
                &task_junction.to_string_lossy(),
                &victim.to_string_lossy(),
            ])
            .creation_flags(CREATE_NO_WINDOW_FLAG)
            .status()
            .unwrap();
        assert!(st1.success());

        let err1 = TaskStaging::create(&state_a, task_id).unwrap_err();
        assert_eq!(err1.kind(), io::ErrorKind::AlreadyExists);
        assert!(!victim.join("input").exists());
        assert!(!victim.join("scratch").exists());

        // 2. Pre-planted junction at <state_root>/tasks itself.
        let state_b = tmp.path().join("state_b");
        crate::state_root::ensure_private_state_root(&state_b).unwrap();
        let parent_tasks_junction = state_b.join("tasks");
        let st2 = Command::new("cmd")
            .args([
                "/C",
                "mklink",
                "/J",
                &parent_tasks_junction.to_string_lossy(),
                &victim.to_string_lossy(),
            ])
            .creation_flags(CREATE_NO_WINDOW_FLAG)
            .status()
            .unwrap();
        assert!(st2.success());

        let task_b = Uuid::new_v4();
        let err2 = TaskStaging::create(&state_b, task_b).unwrap_err();
        assert_eq!(err2.kind(), io::ErrorKind::PermissionDenied);
        assert!(!victim.join(task_b.simple().to_string()).exists());

        // 3. Exclusively locked input source is rejected without hanging or copying.
        let locked_src = tmp.path().join("locked_input.txt");
        fs::write(&locked_src, b"secret").unwrap();
        let _lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(&locked_src)
            .unwrap();
        let state_c = tmp.path().join("state_c");
        let staging_c = TaskStaging::create(&state_c, Uuid::new_v4()).unwrap();
        let err3 = staging_c
            .materialize_inputs(&[SelectedInput {
                logical_name: "locked.txt".to_owned(),
                source_path: locked_src.to_string_lossy().into_owned(),
                expected_sha256: sha256_of(b"secret"),
                expected_bytes: 6,
            }])
            .unwrap_err();
        assert_eq!(err3.code, DenialCode::UntrustedInput);
    }
}
