//! Two apps whose bundle names differ only in letter case: the personal app's new `Expense.app`
//! and the business app's former `expense.app`. On a case-insensitive volume (APFS by default,
//! what `/Applications` is) they are the same folder. These tests run in a temp dir on such a
//! volume (macOS, where the bug lives); on a case-sensitive one there is no collision to test and
//! they return early. The real Trash is never touched.
use otherwise_core::bundle::{self, Blocker, Other};
use otherwise_core::catalog::{self, AppEntry};
use otherwise_core::detect;
use otherwise_core::install::{self, InstallError, Request};
use otherwise_core::layout::Layout;
use otherwise_core::platform::Os;
use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;

const PERSONAL_ID: &str = "com.otherwisetech.expense-me";
const BUSINESS_ID: &str = "io.github.otherwisetech.expense";

/// Expense (personal): `Expense.app`, formerly `expense me.app`.
fn personal() -> AppEntry {
    let e = catalog::bundled().apps.into_iter().find(|a| a.id == "expense-me").unwrap();
    assert_eq!((e.app_name(), e.bundle_names()), ("Expense", vec!["Expense", "expense me"]));
    e
}

/// Expense Business: `Expense Business.app`, formerly `expense.app`.
fn business() -> AppEntry {
    let mut e = personal();
    e.id = "expense".into();
    e.name = "Expense Business".into();
    e.repo = "otherwisetech/expense-rs".into();
    e.bundle_id = BUSINESS_ID.into();
    e.install_name = "expense".into();
    e.app_name = Some("Expense Business".into());
    e.former_app_names = vec!["expense".into()];
    e
}

fn plist(id: &str, exe: &str, version: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>{id}</string>
  <key>CFBundleExecutable</key><string>{exe}</string>
  <key>CFBundleShortVersionString</key><string>{version}</string>
</dict>
</plist>"#
    )
}

/// A bundle on disk with these executables in `Contents/MacOS`.
fn put_bundle(app: &Path, id: &str, exes: &[&str], version: &str) {
    fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
    fs::write(app.join("Contents/Info.plist"), plist(id, exes[0], version)).unwrap();
    for x in exes {
        fs::write(app.join("Contents/MacOS").join(x), format!("#!/bin/sh\necho {x} {version}\n")).unwrap();
    }
}

/// A release zip holding `<bundle>.app`, like `ditto -c -k --keepParent`.
fn zip_bundle(dir: &Path, bundle: &str, id: &str, exes: &[&str], version: &str) -> PathBuf {
    let path = dir.join(format!("{bundle}-{version}.zip"));
    let mut z = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    let opts = SimpleFileOptions::default();
    z.add_directory(format!("{bundle}.app/Contents/MacOS/"), opts).unwrap();
    z.start_file(format!("{bundle}.app/Contents/Info.plist"), opts).unwrap();
    z.write_all(plist(id, exes[0], version).as_bytes()).unwrap();
    for x in exes {
        z.start_file(format!("{bundle}.app/Contents/MacOS/{x}"), opts.unix_permissions(0o755)).unwrap();
        z.write_all(format!("#!/bin/sh\necho {x} {version}\n").as_bytes()).unwrap();
    }
    z.finish().unwrap();
    path
}

struct Env {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    trash_dir: PathBuf,
    trashed: RefCell<Vec<PathBuf>>,
}

impl Env {
    /// None on a case-sensitive volume.
    fn new() -> Option<Env> {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        fs::create_dir_all(root.join("Probe.app")).unwrap();
        if !root.join("probe.APP").exists() {
            eprintln!("case-sensitive temp volume: no collision to test here");
            return None;
        }
        fs::remove_dir(root.join("Probe.app")).unwrap();
        let trash_dir = root.join("Trash");
        fs::create_dir_all(&trash_dir).unwrap();
        fs::create_dir_all(root.join("downloads")).unwrap();
        fs::create_dir_all(root.join("Applications")).unwrap();
        Some(Env { _tmp: tmp, root, trash_dir, trashed: RefCell::new(vec![]) })
    }

    fn trash(&self, p: &Path) -> std::io::Result<()> {
        let n = self.trashed.borrow().len();
        let dest = self.trash_dir.join(format!("{n}-{}", p.file_name().unwrap().to_string_lossy()));
        fs::rename(p, &dest)?;
        self.trashed.borrow_mut().push(dest);
        Ok(())
    }

    fn mac(&self) -> Layout {
        let home = self.root.join("home");
        let mut l = Layout::for_os(Os::Macos, home.clone(), None);
        l.mac_dirs = vec![self.apps(), home.join("Applications")];
        l
    }

    fn apps(&self) -> PathBuf {
        self.root.join("Applications")
    }

    fn downloads(&self) -> PathBuf {
        self.root.join("downloads")
    }
}

fn req<'a>(e: &'a AppEntry, l: &'a Layout, archive: &'a Path, tag: &'a str, existing: Option<&'a Path>) -> Request<'a> {
    Request { entry: e, layout: l, archive, tag, asset: "x-macos-arm64.zip", sha256: "00", existing, overlay: false, now: 1_800_000_000 }
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir).unwrap().flatten().map(|d| d.file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

fn macos_dir(app: &Path) -> Vec<String> {
    names_in(&app.join("Contents/MacOS"))
}

/// The business bundle as 0.9.26 left it: `expense.app` with both binaries.
fn assert_business_intact(app: &Path, version: &str) {
    let p = detect::read_info_plist(app).unwrap();
    assert_eq!(detect::plist_string(&p, "CFBundleIdentifier").as_deref(), Some(BUSINESS_ID));
    assert_eq!(detect::plist_string(&p, "CFBundleShortVersionString").as_deref(), Some(version));
    assert_eq!(macos_dir(app), ["expense", "expense-cli"]);
}

#[test]
#[cfg_attr(windows, ignore = "macOS bundles")]
fn personal_expense_app_is_not_the_business_apps_former_name() {
    let Some(env) = Env::new() else { return };
    let l = env.mac();
    let trash = |p: &Path| env.trash(p);
    let apps = env.apps();
    // the personal app at its new name; the business app was never installed
    put_bundle(&apps.join("Expense.app"), PERSONAL_ID, &["expense-me"], "0.3.24");
    let biz = business();
    assert!(apps.join("expense.app").join("Contents").is_dir(), "same folder on this volume");

    assert_eq!(detect::detect(&biz, &l), None, "Expense.app is not the business app's old expense.app");
    let me = detect::detect(&personal(), &l).unwrap();
    assert_eq!((me.path, me.version.as_deref()), (apps.join("Expense.app"), Some("0.3.24")));

    // nothing done in the business app's name touches the personal bundle
    assert!(matches!(install::uninstall(&biz, &l, &apps.join("expense.app"), &trash), Err(InstallError::NotOurs(_))));
    let v = zip_bundle(&env.downloads(), "Expense Business", BUSINESS_ID, &["expense", "expense-cli"], "0.9.27");
    assert!(matches!(install::install(&req(&biz, &l, &v, "v0.9.27", Some(&apps.join("expense.app"))), &trash), Err(InstallError::NotOurs(_))));
    assert!(env.trashed.borrow().is_empty());
    // a fresh business install goes to its own name, next to the personal app
    let out = install::install(&req(&biz, &l, &v, "v0.9.27", None), &trash).unwrap();
    assert_eq!(out.path, apps.join("Expense Business.app"));
    assert_eq!(names_in(&apps), ["Expense Business.app", "Expense.app"]);
    assert_eq!(macos_dir(&apps.join("Expense.app")), ["expense-me"]);
    assert!(env.trashed.borrow().is_empty());
    assert_eq!(bundle::blocker(&personal(), &l, Some(&apps.join("Expense.app")), &[]), Blocker::Clear);
}

#[test]
#[cfg_attr(windows, ignore = "macOS bundles")]
fn installing_expense_never_clobbers_the_old_business_bundle() {
    let Some(env) = Env::new() else { return };
    let l = env.mac();
    let trash = |p: &Path| env.trash(p);
    let apps = env.apps();
    let (me, biz) = (personal(), business());
    put_bundle(&apps.join("expense.app"), BUSINESS_ID, &["expense", "expense-cli"], "0.9.26");

    // the business app is found under its former name; the personal app isn't installed
    let b = detect::detect(&biz, &l).unwrap();
    assert_eq!(b.path, apps.join("expense.app"));
    assert_eq!(detect::detect(&me, &l), None);

    // installing Expense directly is refused: its Expense.app is the business expense.app
    let v24 = zip_bundle(&env.downloads(), "Expense", PERSONAL_ID, &["expense-me"], "0.3.24");
    match install::install(&req(&me, &l, &v24, "v0.3.24", None), &trash) {
        Err(InstallError::Occupied { path, bundle_id }) => assert_eq!((path, bundle_id.as_str()), (apps.join("expense.app"), BUSINESS_ID)),
        other => panic!("expected Occupied, got {other:?}"),
    }
    assert_business_intact(&apps.join("expense.app"), "0.9.26");
    assert_eq!(names_in(&apps), ["expense.app"], "nothing merged in, no staging left");
    assert!(env.trashed.borrow().is_empty());

    // the planner updates the business app first (its update renames it away) …
    let other = |has_update| [Other { entry: &biz, installed: Some(b.path.as_path()), has_update }];
    assert_eq!(bundle::blocker(&me, &l, None, &other(true)), Blocker::UpdateFirst("expense".into()));
    // … and stops with a clear conflict when there is no such update
    match bundle::blocker(&me, &l, None, &other(false)) {
        Blocker::Conflict { occupied, other } => {
            assert_eq!((occupied.path, occupied.bundle_id.as_str(), other.as_deref()), (apps.join("expense.app"), BUSINESS_ID, Some("Expense Business")));
        }
        x => panic!("expected Conflict, got {x:?}"),
    }
    assert!(bundle::renames_away(&biz, &l, &b.path), "update all puts this one first");
    let msg = InstallError::Occupied { path: apps.join("expense.app"), bundle_id: BUSINESS_ID.into() }.to_string();
    assert!(msg.contains("expense.app") && msg.contains(BUSINESS_ID), "{msg}");

    // the business update: Expense Business.app in, old expense.app to the Trash
    let v27 = zip_bundle(&env.downloads(), "Expense Business", BUSINESS_ID, &["expense", "expense-cli"], "0.9.27");
    let out = install::install(&req(&biz, &l, &v27, "v0.9.27", Some(&b.path)), &trash).unwrap();
    assert_eq!((out.path.clone(), out.leftover), (apps.join("Expense Business.app"), None));
    assert_eq!(names_in(&apps), ["Expense Business.app"]);
    assert_business_intact(&env.trashed.borrow()[0], "0.9.26");

    // now Expense installs at its own name and the business app is untouched
    assert_eq!(bundle::blocker(&me, &l, None, &[]), Blocker::Clear);
    let out = install::install(&req(&me, &l, &v24, "v0.3.24", None), &trash).unwrap();
    assert_eq!(out.path, apps.join("Expense.app"));
    assert_eq!(names_in(&apps), ["Expense Business.app", "Expense.app"]);
    assert_business_intact(&apps.join("Expense Business.app"), "0.9.27");
    assert_eq!(macos_dir(&apps.join("Expense.app")), ["expense-me"]);
    assert_eq!(detect::detect(&me, &l).unwrap().version.as_deref(), Some("0.3.24"));
    assert_eq!(detect::detect(&biz, &l).unwrap().path, apps.join("Expense Business.app"));
    assert_eq!(env.trashed.borrow().len(), 1);
}

#[test]
#[cfg_attr(windows, ignore = "macOS bundles")]
fn updating_old_expense_me_waits_for_the_business_rename() {
    let Some(env) = Env::new() else { return };
    let l = env.mac();
    let trash = |p: &Path| env.trash(p);
    let apps = env.apps();
    let (me, biz) = (personal(), business());
    // both apps under their old names: the state before the rename
    put_bundle(&apps.join("expense.app"), BUSINESS_ID, &["expense", "expense-cli"], "0.9.26");
    put_bundle(&apps.join("expense me.app"), PERSONAL_ID, &["expense-me"], "0.3.23");
    let m = detect::detect(&me, &l).unwrap();
    let b = detect::detect(&biz, &l).unwrap();
    assert_eq!((m.path.clone(), b.path.clone()), (apps.join("expense me.app"), apps.join("expense.app")));

    // the personal update would write Expense.app = expense.app: refused, both left as they were
    let v24 = zip_bundle(&env.downloads(), "Expense", PERSONAL_ID, &["expense-me"], "0.3.24");
    assert!(matches!(install::install(&req(&me, &l, &v24, "v0.3.24", Some(&m.path)), &trash), Err(InstallError::Occupied { .. })));
    assert_business_intact(&apps.join("expense.app"), "0.9.26");
    assert_eq!(names_in(&apps), ["expense me.app", "expense.app"]);
    assert!(env.trashed.borrow().is_empty());
    let others = [Other { entry: &biz, installed: Some(b.path.as_path()), has_update: true }, Other { entry: &me, installed: Some(m.path.as_path()), has_update: true }];
    assert_eq!(bundle::blocker(&me, &l, Some(&m.path), &others), Blocker::UpdateFirst("expense".into()));
    // the business update itself has nothing in its way, and goes first in "update all"
    assert_eq!(bundle::blocker(&biz, &l, Some(&b.path), &others), Blocker::Clear);
    assert!(bundle::renames_away(&biz, &l, &b.path) && bundle::renames_away(&me, &l, &m.path));

    let v27 = zip_bundle(&env.downloads(), "Expense Business", BUSINESS_ID, &["expense", "expense-cli"], "0.9.27");
    install::install(&req(&biz, &l, &v27, "v0.9.27", Some(&b.path)), &trash).unwrap();
    assert_eq!(bundle::blocker(&me, &l, Some(&m.path), &others), Blocker::Clear);
    let out = install::install(&req(&me, &l, &v24, "v0.3.24", Some(&m.path)), &trash).unwrap();
    assert_eq!((out.path.clone(), out.leftover), (apps.join("Expense.app"), None));
    assert_eq!(names_in(&apps), ["Expense Business.app", "Expense.app"]);
    assert_business_intact(&apps.join("Expense Business.app"), "0.9.27");
    let trashed: Vec<String> = env.trashed.borrow().iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(trashed, ["0-expense.app", "1-expense me.app"]);
}

#[test]
#[cfg_attr(windows, ignore = "macOS bundles")]
fn detection_reports_the_name_on_disk_and_ignores_the_damaged_merge() {
    let Some(env) = Env::new() else { return };
    let l = env.mac();
    let trash = |p: &Path| env.trash(p);
    let apps = env.apps();
    // what unzipping Expense over the business expense.app left: the personal Info.plist with the
    // business binaries. It is not the business app any more, and not a working personal app
    // either: neither entry may update or trash it on the other's behalf.
    put_bundle(&apps.join("expense.app"), BUSINESS_ID, &["expense", "expense-cli"], "0.9.26");
    fs::write(apps.join("Expense.app/Contents/Info.plist"), plist(PERSONAL_ID, "expense-me", "0.3.24")).unwrap();
    assert_eq!(detect::detect(&business(), &l), None);
    let me = detect::detect(&personal(), &l).unwrap();
    assert_eq!(me.path, apps.join("expense.app"), "spelled as on disk, so ps and the Trash see it");
    assert!(matches!(install::uninstall(&business(), &l, &me.path, &trash), Err(InstallError::NotOurs(_))));

    // an install of an app whose name points at a folder with no Info.plist: refused, kept
    let env = Env::new().unwrap();
    let l = env.mac();
    let apps = env.apps();
    fs::create_dir_all(apps.join("expense.app/Contents")).unwrap();
    let v = zip_bundle(&env.downloads(), "Expense", PERSONAL_ID, &["expense-me"], "0.3.24");
    match install::install(&req(&personal(), &l, &v, "v0.3.24", None), &|p: &Path| env.trash(p)) {
        Err(e @ InstallError::Occupied { .. }) => assert!(e.to_string().contains("expense.app")),
        other => panic!("expected Occupied, got {other:?}"),
    }
    assert!(apps.join("expense.app/Contents").is_dir());
}
