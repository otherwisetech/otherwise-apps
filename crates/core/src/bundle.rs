//! Which bundle on disk is which app. `/Applications` on macOS is case-insensitive (APFS by
//! default), so `Expense.app` and `expense.app` are the same folder: a catalog bundle name can
//! resolve to another app's bundle. A bundle counts as an app's only when its
//! `CFBundleIdentifier` is the entry's `bundleId`; nothing else is ever replaced, merged into
//! or moved to the Trash on its behalf.
use crate::catalog::AppEntry;
use crate::detect;
use crate::layout::Layout;
use crate::platform::Os;
use std::path::{Path, PathBuf};

/// The `CFBundleIdentifier` of the bundle at `app`.
pub fn bundle_id(app: &Path) -> Option<String> {
    detect::read_info_plist(app).and_then(|p| detect::plist_string(&p, "CFBundleIdentifier"))
}

/// Whether the install at `path` is `e`'s. macOS: a bundle whose `CFBundleIdentifier` is the
/// entry's. Windows / Linux installs live in a folder named after the app id, so the path is
/// enough there.
pub fn owns(os: Os, e: &AppEntry, path: &Path) -> bool {
    match os {
        Os::Macos => path.join("Contents").is_dir() && bundle_id(path).as_deref() == Some(e.bundle_id.as_str()),
        Os::Windows | Os::Linux => true,
    }
}

/// Whether `a` and `b` are the same file or folder on disk (whatever their spelling).
pub fn same_file(a: &Path, b: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match (std::fs::metadata(a), std::fs::metadata(b)) {
            (Ok(x), Ok(y)) => x.dev() == y.dev() && x.ino() == y.ino(),
            _ => false,
        }
    }
    #[cfg(not(unix))]
    {
        match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
            (Ok(x), Ok(y)) => x == y,
            _ => false,
        }
    }
}

/// Whether two paths name the same place on a case-insensitive volume (they need not exist).
pub fn same_name(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

/// `path` spelled as it is on disk: on a case-insensitive volume `expense.app` may really be
/// `Expense.app`. Unchanged when it doesn't exist or its folder can't be read.
pub fn on_disk(path: &Path) -> PathBuf {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else { return path.to_path_buf() };
    let Ok(rd) = std::fs::read_dir(dir) else { return path.to_path_buf() };
    let names: Vec<std::ffi::OsString> = rd.flatten().map(|d| d.file_name()).collect();
    if names.iter().any(|n| n == name) {
        return path.to_path_buf();
    }
    let want = name.to_string_lossy().to_lowercase();
    names.into_iter().find(|n| n.to_string_lossy().to_lowercase() == want).map(|n| dir.join(n)).unwrap_or_else(|| path.to_path_buf())
}

/// Something that isn't the app sits where installing it would write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Occupied {
    /// As spelled on disk.
    pub path: PathBuf,
    /// Its `CFBundleIdentifier`; empty when it has none.
    pub bundle_id: String,
}

/// What occupies the place an install / update of `e` (currently at `existing`) would write, when
/// it is not `e` (macOS; elsewhere installs are folders named after the app id).
pub fn occupant(e: &AppEntry, layout: &Layout, existing: Option<&Path>) -> Option<Occupied> {
    if layout.os != Os::Macos {
        return None;
    }
    let dest = layout.install_target(e, existing);
    if std::fs::symlink_metadata(&dest).is_err() || owns(layout.os, e, &dest) {
        return None;
    }
    Some(Occupied { path: on_disk(&dest), bundle_id: bundle_id(&dest).unwrap_or_default() })
}

/// Whether updating `e`, installed at `existing`, moves it to another bundle name (a rename in
/// the catalog), which frees `existing`.
pub fn renames_away(e: &AppEntry, layout: &Layout, existing: &Path) -> bool {
    layout.os == Os::Macos && !same_name(&layout.install_target(e, Some(existing)), existing)
}

/// Another app the planner knows about: its entry, where it is installed, whether an update is
/// available for it.
#[derive(Debug, Clone, Copy)]
pub struct Other<'a> {
    pub entry: &'a AppEntry,
    pub installed: Option<&'a Path>,
    pub has_update: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Blocker {
    /// Nothing in the way.
    Clear,
    /// The place is taken by this other app's old-named bundle, and its pending update moves it
    /// to its new name: update that app first.
    UpdateFirst(String),
    /// The place is taken by something that won't move by itself: stop and tell the user.
    Conflict { occupied: Occupied, other: Option<String> },
}

/// What has to happen before `e` (installed at `existing`) can be installed / updated.
pub fn blocker(e: &AppEntry, layout: &Layout, existing: Option<&Path>, others: &[Other]) -> Blocker {
    let Some(occupied) = occupant(e, layout, existing) else { return Blocker::Clear };
    let dest = layout.install_target(e, existing);
    let owner = others.iter().find(|o| o.entry.id != e.id && !occupied.bundle_id.is_empty() && o.entry.bundle_id == occupied.bundle_id);
    if let Some(o) = owner
        && let Some(at) = o.installed
        && o.has_update
        && same_file(at, &occupied.path)
        && renames_away(o.entry, layout, at)
        && !same_name(&layout.install_target(o.entry, Some(at)), &dest)
    {
        return Blocker::UpdateFirst(o.entry.id.clone());
    }
    Blocker::Conflict { occupied, other: owner.map(|o| o.entry.name.clone()) }
}
