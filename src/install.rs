//! Installing haze on Windows and taking it off again, for the current user only: no
//! administrator rights, and haze can still replace its own files to update.
//!
//! The installer is its own small program (`src/setup.rs`, the `haze-setup` binary),
//! since haze.exe can't start without ffmpeg's DLLs beside it. Inside it is the
//! release's Windows zip: haze.exe and those DLLs. It unpacks that into the user's
//! programs folder, with a Start menu entry and one in the system's list of installed
//! apps, whose *Uninstall* runs `haze.exe --uninstall`. The windows for both are in
//! `ui::setup`.
//!
//! Settings, sources, logins and recordings live elsewhere and stay.

use std::path::{Path, PathBuf};

pub const EXE: &str = "haze.exe";
pub const UNINSTALL_ARG: &str = "--uninstall";
/// Install or uninstall without a window.
pub const QUIET_ARG: &str = "--quiet";
const SHORTCUT: &str = "haze.lnk";
/// Where the zip is unpacked, inside the folder, before its files take their places.
const UNPACKING: &str = ".haze-setup";
/// Where the files there were go while the new ones take their places, to be put
/// back if that fails.
const PREVIOUS: &str = ".haze-previous";
/// What uninstalling couldn't delete goes into the temporary folder, under this name.
const UNINSTALLED: &str = "haze-uninstalled-";
/// Why a run without a window failed, in the temporary folder: such a program has
/// nowhere to print to.
const LOG: &str = "haze-setup.log";
/// What Windows says when a file is open in a way that keeps it from being written:
/// a running program's own file, or a DLL it loaded.
const SHARING_VIOLATION: i32 = 32;

/// Install haze from `zip` (the release's Windows zip), or replace the copy that's
/// there. Returns the installed executable.
pub fn install(zip: &[u8], desktop: bool) -> Result<PathBuf, String> {
    tidy();
    let folder = folder()?;
    let exe = place(zip, &folder)?;
    sys::shortcut(&sys::known_folder(sys::Known::StartMenu)?.join(SHORTCUT), &exe).map_err(|e| format!("Start menu entry: {e}"))?;
    if desktop {
        sys::shortcut(&sys::known_folder(sys::Known::Desktop)?.join(SHORTCUT), &exe).map_err(|e| format!("desktop shortcut: {e}"))?;
    }
    sys::register(&exe, folder_size(&folder)).map_err(|e| format!("list of installed apps: {e}"))?;
    Ok(exe)
}

/// Take haze off this computer. Settings, sources, logins and recordings stay.
///
/// Once haze.exe is gone, the shortcuts and the entry in the list of installed apps
/// go too, even if some other file or the folder itself stays (another program may
/// be looking into it). While haze.exe is still there, they stay, to try again.
pub fn uninstall() -> Result<(), String> {
    let folder = folder()?;
    if !folder.join(EXE).exists() {
        return Err("haze isn't installed".into());
    }
    // Not from inside the folder, or it couldn't be removed.
    let _ = std::env::set_current_dir(std::env::temp_dir());
    // A running program, as this one is, can't delete its own files, only move them.
    // Moved to the temporary folder, they go the next time haze is installed or
    // starts (`tidy`), or when Windows cleans that folder up.
    let aside = std::env::temp_dir().join(format!("{UNINSTALLED}{:016x}", fastrand::u64(..)));
    let left = clear(&folder, &aside);
    if folder.join(EXE).exists() {
        return Err(left.err().unwrap_or_else(|| "haze.exe couldn't be removed".into()));
    }
    for known in [sys::Known::StartMenu, sys::Known::Desktop] {
        if let Ok(dir) = sys::known_folder(known) {
            let _ = std::fs::remove_file(dir.join(SHORTCUT));
        }
    }
    sys::unregister().map_err(|e| format!("list of installed apps: {e}"))?;
    if let Err(e) = left {
        note(&format!("uninstalled, but left behind: {e}"));
    }
    Ok(())
}

/// Remove what earlier uninstalls had to leave in the temporary folder.
pub fn tidy() {
    let temp = std::env::temp_dir();
    let left = std::fs::read_dir(&temp).into_iter().flatten().filter_map(Result::ok);
    for entry in left.filter(|e| e.file_name().to_string_lossy().starts_with(UNINSTALLED)) {
        let _ = std::fs::remove_dir_all(entry.path());
    }
}

/// Write why something failed where it can be read later ([`LOG`]).
pub fn note(what: &str) {
    use std::io::Write;
    let log = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join(LOG));
    if let Ok(mut log) = log {
        let _ = writeln!(log, "haze {}: {what}", env!("CARGO_PKG_VERSION"));
    }
}

/// The version of the haze that's installed, if one is ("" when it doesn't say).
pub fn installed() -> Option<String> {
    let exe = folder().ok()?.join(EXE);
    exe.exists().then(|| sys::file_version(&exe).unwrap_or_default())
}

/// As haze starts: show its version and size in the list of installed apps, which
/// fall behind when it updates itself. Does nothing in a copy that wasn't installed.
pub fn keep_version() -> Result<(), String> {
    note_version(env!("CARGO_PKG_VERSION"))
}

/// After `version` was put in place of the running haze (`haze self-update`): the
/// list of installed apps shows it. Does nothing in a copy that wasn't installed.
pub fn note_version(version: &str) -> Result<(), String> {
    let here = std::env::current_exe().and_then(|p| p.canonicalize()).ok();
    let folder = folder()?;
    let installed = folder.join(EXE).canonicalize().ok();
    if here.is_none() || here != installed {
        return Ok(());
    }
    sys::set_version(version, folder_size(&folder)).map_err(|e| format!("list of installed apps: {e}"))
}

/// `a` is a newer `major.minor.patch` than `b`.
pub fn is_newer(a: &str, b: &str) -> bool {
    let parse = |v: &str| -> Vec<u64> { v.trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0)).collect() };
    parse(a) > parse(b)
}

/// `%LOCALAPPDATA%\Programs\haze`.
fn folder() -> Result<PathBuf, String> {
    Ok(sys::known_folder(sys::Known::Programs)?.join("haze"))
}

/// Unpack `zip` into `folder`: into a folder inside it first, so that a zip that
/// can't be read leaves the copy there as it was.
fn place(zip: &[u8], folder: &Path) -> Result<PathBuf, String> {
    let exe = folder.join(EXE);
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    if exe.exists() {
        open_for_writing(&exe)?;
    }
    let unpacking = folder.join(UNPACKING);
    let packed = folder.join(".haze-setup.zip");
    let unpacked = (|| {
        let _ = std::fs::remove_dir_all(&unpacking);
        std::fs::create_dir_all(&unpacking).map_err(|e| e.to_string())?;
        std::fs::write(&packed, zip).map_err(|e| e.to_string())?;
        untar(&packed, &unpacking)?;
        flatten(&unpacking)
    })();
    let _ = std::fs::remove_file(&packed);
    let placed = unpacked.and_then(|()| take_places(&unpacking, folder));
    let _ = std::fs::remove_dir_all(&unpacking);
    placed.map_err(|e| format!("unpacking haze: {e}"))?;
    Ok(exe)
}

/// Windows doesn't let a running program's file be opened to write.
fn open_for_writing(exe: &Path) -> Result<(), String> {
    match std::fs::OpenOptions::new().write(true).open(exe) {
        Ok(_) => Ok(()),
        Err(e) if e.raw_os_error() == Some(SHARING_VIOLATION) => Err("haze is open. Close it, then try again.".into()),
        Err(e) => Err(format!("replacing haze.exe: {e}")),
    }
}

/// The `tar` Windows has had since 10 reads zips (as macOS's does); the updater
/// unpacks with it too. Named in full, so no other `tar` on the PATH is taken.
fn untar(zip: &Path, into: &Path) -> Result<(), String> {
    let tar = if cfg!(windows) {
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join(r"System32\tar.exe")
    } else {
        PathBuf::from("tar")
    };
    let out = std::process::Command::new(&tar).arg("-xf").arg(zip).arg("-C").arg(into).output().map_err(|e| format!("tar: {e}"))?;
    if out.status.success() { Ok(()) } else { Err(format!("tar: {}", String::from_utf8_lossy(&out.stderr).trim())) }
}

/// The zip holds one folder (`haze-<v>-windows-x64`); its files move up into `dir`.
fn flatten(dir: &Path) -> Result<(), String> {
    let inner = std::fs::read_dir(dir).map_err(|e| e.to_string())?.filter_map(Result::ok).map(|e| e.path()).find(|p| p.is_dir());
    if let Some(inner) = inner {
        for entry in std::fs::read_dir(&inner).map_err(|e| e.to_string())?.filter_map(Result::ok) {
            std::fs::rename(entry.path(), dir.join(entry.file_name())).map_err(|e| e.to_string())?;
        }
        std::fs::remove_dir(&inner).map_err(|e| e.to_string())?;
    }
    if dir.join(EXE).is_file() { Ok(()) } else { Err("there's no haze.exe in it".into()) }
}

/// The files in `new` take the place of everything in `folder` (an older version,
/// its DLLs, what an update left), apart from `new` itself. What was there is moved
/// aside first and put back if anything fails, so the folder ends up with one whole
/// version or the other.
fn take_places(new: &Path, folder: &Path) -> Result<(), String> {
    let entries = |dir: &Path| -> Result<Vec<PathBuf>, String> {
        Ok(std::fs::read_dir(dir).map_err(|e| e.to_string())?.filter_map(Result::ok).map(|e| e.path()).collect())
    };
    let previous = folder.join(PREVIOUS);
    let _ = std::fs::remove_dir_all(&previous);
    std::fs::create_dir_all(&previous).map_err(|e| e.to_string())?;
    let old: Vec<PathBuf> = entries(folder)?.into_iter().filter(|p| p != new && p != &previous).collect();
    let mut moved = Vec::new();
    let mut placed = Vec::new();
    let swapped = (|| {
        for path in &old {
            let Some(name) = path.file_name() else { continue };
            std::fs::rename(path, previous.join(name)).map_err(|e| format!("moving {} aside: {e}", name.display()))?;
            moved.push(name.to_owned());
        }
        for path in entries(new)? {
            let Some(name) = path.file_name() else { continue };
            std::fs::rename(&path, folder.join(name)).map_err(|e| format!("putting {} in place: {e}", name.display()))?;
            placed.push(name.to_owned());
        }
        Ok(())
    })();
    if swapped.is_err() {
        for name in placed {
            let _ = std::fs::rename(folder.join(&name), new.join(&name));
        }
        for name in moved {
            let _ = std::fs::rename(previous.join(&name), folder.join(&name));
        }
    }
    let _ = std::fs::remove_dir_all(&previous);
    swapped
}

/// Empty `folder` and remove it. What can't be deleted (this running program, the
/// DLLs it loaded) is moved into `aside` instead. Goes on past what it can't remove,
/// and says what that was.
fn clear(folder: &Path, aside: &Path) -> Result<(), String> {
    let mut left = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(|e| e.to_string())?.filter_map(Result::ok) {
        let path = entry.path();
        let gone = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
        if gone.is_err() {
            let moved = std::fs::create_dir_all(aside).and_then(|()| std::fs::rename(&path, aside.join(entry.file_name())));
            if let Err(e) = moved {
                left.push(format!("{}: {e}", entry.file_name().display()));
            }
        }
    }
    if let Err(e) = std::fs::remove_dir(folder) {
        left.push(format!("{}: {e}", folder.display()));
    }
    if left.is_empty() { Ok(()) } else { Err(left.join("; ")) }
}

/// How big the installed files are, in KiB, for the list of installed apps.
fn folder_size(folder: &Path) -> u32 {
    let bytes: u64 =
        std::fs::read_dir(folder).into_iter().flatten().filter_map(Result::ok).filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum();
    (bytes / 1024).min(u64::from(u32::MAX)) as u32
}

#[cfg(windows)]
mod sys {
    use std::path::{Path, PathBuf};
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile,
    };
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_DWORD, REG_SZ, REG_VALUE_TYPE, RegDeleteTreeW, RegSetKeyValueW};
    use windows::Win32::UI::Shell::{
        FOLDERID_Desktop, FOLDERID_Programs, FOLDERID_UserProgramFiles, IShellLinkW, KF_FLAG_CREATE, SHGetKnownFolderPath, ShellLink,
    };
    use windows::core::{GUID, HSTRING, Interface, w};

    /// haze in the system's list of installed apps.
    const ENTRY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\haze";

    #[derive(Clone, Copy)]
    pub enum Known {
        /// `%LOCALAPPDATA%\Programs`
        Programs,
        /// The Start menu's programs.
        StartMenu,
        Desktop,
    }

    /// One of the user's folders, wherever it was moved to (the desktop to OneDrive, say).
    pub fn known_folder(known: Known) -> Result<PathBuf, String> {
        let id: &GUID = match known {
            Known::Programs => &FOLDERID_UserProgramFiles,
            Known::StartMenu => &FOLDERID_Programs,
            Known::Desktop => &FOLDERID_Desktop,
        };
        // SAFETY: the path is copied, then freed as the call asks.
        unsafe {
            let path = SHGetKnownFolderPath(id, KF_FLAG_CREATE, None).map_err(|e| format!("Windows folder: {e}"))?;
            let copied = path.to_string();
            CoTaskMemFree(Some(path.as_ptr().cast()));
            copied.map(PathBuf::from).map_err(|e| format!("Windows folder: {e}"))
        }
    }

    /// A shortcut to `target` at `at`, replacing one that's there.
    pub fn shortcut(at: &Path, target: &Path) -> windows::core::Result<()> {
        // SAFETY: COM is set up on this thread first; the strings outlive the calls.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            // No working folder: haze running from inside its own would keep it from
            // being removed.
            link.SetPath(&HSTRING::from(target))?;
            link.cast::<IPersistFile>()?.Save(&HSTRING::from(at), true)
        }
    }

    /// The version an executable carries (build.rs puts haze's there).
    pub fn file_version(exe: &Path) -> Option<String> {
        let exe = HSTRING::from(exe);
        // SAFETY: `info` has the size asked for and outlives `fixed`, which points into
        // it and is read only when it's as long as what it's read as.
        unsafe {
            let mut info = vec![0u8; GetFileVersionInfoSizeW(&exe, None) as usize];
            GetFileVersionInfoW(&exe, None, info.len() as u32, info.as_mut_ptr().cast()).ok()?;
            let (mut fixed, mut len) = (std::ptr::null_mut(), 0);
            let found = VerQueryValueW(info.as_ptr().cast(), w!("\\"), &mut fixed, &mut len).as_bool();
            if !found || (len as usize) < size_of::<VS_FIXEDFILEINFO>() {
                return None;
            }
            let v = fixed.cast::<VS_FIXEDFILEINFO>().read_unaligned();
            Some(format!("{}.{}.{}", v.dwFileVersionMS >> 16, v.dwFileVersionMS & 0xffff, v.dwFileVersionLS >> 16))
        }
    }

    pub fn register(exe: &Path, size_kib: u32) -> windows::core::Result<()> {
        let path = exe.display();
        set_text("DisplayName", "haze")?;
        set_version(env!("CARGO_PKG_VERSION"), size_kib)?;
        set_text("DisplayIcon", &path.to_string())?;
        set_text("Publisher", "domknez")?;
        set_text("URLInfoAbout", env!("CARGO_PKG_REPOSITORY"))?;
        if let Some(dir) = exe.parent() {
            set_text("InstallLocation", &dir.display().to_string())?;
        }
        set_text("UninstallString", &format!("\"{path}\" {}", super::UNINSTALL_ARG))?;
        set_text("QuietUninstallString", &format!("\"{path}\" {} {}", super::UNINSTALL_ARG, super::QUIET_ARG))?;
        set_number("NoModify", 1)?;
        set_number("NoRepair", 1)
    }

    pub fn set_version(version: &str, size_kib: u32) -> windows::core::Result<()> {
        set_text("DisplayVersion", version)?;
        set_number("EstimatedSize", size_kib)
    }

    pub fn unregister() -> windows::core::Result<()> {
        // SAFETY: a plain call with a string that outlives it.
        unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(ENTRY)) }.ok()
    }

    fn set_text(name: &str, value: &str) -> windows::core::Result<()> {
        let bytes: Vec<u8> = value.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
        set(name, REG_SZ, &bytes)
    }

    fn set_number(name: &str, value: u32) -> windows::core::Result<()> {
        set(name, REG_DWORD, &value.to_le_bytes())
    }

    /// Set a value of haze's entry in the list of installed apps, made if it isn't there.
    fn set(name: &str, kind: REG_VALUE_TYPE, value: &[u8]) -> windows::core::Result<()> {
        // SAFETY: the strings and `value`, whose length is given, outlive the call.
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(ENTRY),
                &HSTRING::from(name),
                kind.0,
                Some(value.as_ptr().cast()),
                value.len() as u32,
            )
        }
        .ok()
    }
}

/// Away from Windows there's nothing to install into; the rest of this file is
/// still built and tested there.
#[cfg(not(windows))]
mod sys {
    use std::path::{Path, PathBuf};

    const ONLY_WINDOWS: &str = "haze installs this way only on Windows";

    #[derive(Clone, Copy)]
    pub enum Known {
        Programs,
        StartMenu,
        Desktop,
    }

    pub fn known_folder(_: Known) -> Result<PathBuf, String> {
        Err(ONLY_WINDOWS.into())
    }
    pub fn shortcut(_: &Path, _: &Path) -> Result<(), &'static str> {
        Err(ONLY_WINDOWS)
    }
    pub fn file_version(_: &Path) -> Option<String> {
        None
    }
    pub fn register(_: &Path, _: u32) -> Result<(), &'static str> {
        Err(ONLY_WINDOWS)
    }
    pub fn set_version(_: &str, _: u32) -> Result<(), &'static str> {
        Err(ONLY_WINDOWS)
    }
    pub fn unregister() -> Result<(), &'static str> {
        Err(ONLY_WINDOWS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("haze-test-{name}-{:016x}", fastrand::u64(..)));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(dir: &Path, files: &[(&str, &str)]) {
        for (name, text) in files {
            std::fs::write(dir.join(name), text).unwrap();
        }
    }

    fn listed(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }

    #[test]
    fn the_zips_folder_moves_up() {
        let dir = scratch("flatten");
        let inner = dir.join("haze-9.9.9-windows-x64");
        std::fs::create_dir_all(&inner).unwrap();
        write(&inner, &[("haze.exe", "x"), ("avcodec-62.dll", "x")]);
        flatten(&dir).unwrap();
        assert_eq!(listed(&dir), ["avcodec-62.dll", "haze.exe"]);
        std::fs::remove_file(dir.join("haze.exe")).unwrap();
        assert!(flatten(&dir).is_err(), "no haze.exe");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_new_version_replaces_the_old_one_whole() {
        let folder = scratch("places");
        write(&folder, &[("haze.exe", "old"), ("avcodec-61.dll", "old"), ("haze.exe.old", "left by an update")]);
        std::fs::create_dir_all(folder.join(".haze-update")).unwrap();
        let new = folder.join(UNPACKING);
        std::fs::create_dir_all(&new).unwrap();
        write(&new, &[("haze.exe", "new"), ("avcodec-62.dll", "new"), ("LICENSE", "new")]);
        take_places(&new, &folder).unwrap();
        std::fs::remove_dir(&new).unwrap();
        assert_eq!(listed(&folder), ["LICENSE", "avcodec-62.dll", "haze.exe"]);
        assert_eq!(std::fs::read_to_string(folder.join("haze.exe")).unwrap(), "new");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_new_version_that_cant_be_put_in_place_leaves_the_old_one() {
        let folder = scratch("rollback");
        write(&folder, &[("haze.exe", "old"), ("avcodec-61.dll", "old")]);
        let new = folder.join(UNPACKING);
        std::fs::create_dir_all(&new).unwrap();
        // A file named like the folder the old version waits in can't be put in its
        // place, which then holds files: the swap fails partway, whatever the order.
        write(&new, &[("haze.exe", "new"), ("swscale-9.dll", "new"), (PREVIOUS, "in the way")]);
        assert!(take_places(&new, &folder).is_err());
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).ok();
        assert_eq!(read("haze.exe").as_deref(), Some("old"));
        assert_eq!(read("avcodec-61.dll").as_deref(), Some("old"));
        std::fs::remove_dir_all(&new).unwrap();
        assert_eq!(listed(&folder), ["avcodec-61.dll", "haze.exe"], "the old version, whole");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn uninstalling_empties_and_removes_the_folder() {
        let root = scratch("clear");
        let folder = root.join("haze");
        std::fs::create_dir_all(folder.join(".haze-update")).unwrap();
        write(&folder, &[("haze.exe", "x"), ("avutil-60.dll", "x")]);
        clear(&folder, &root.join("aside")).unwrap();
        assert!(!folder.exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn versions_compare_numerically() {
        assert!(is_newer("0.1.25", "0.1.24"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("0.1.24", "0.1.24"));
        assert!(is_newer("0.1.24", ""), "an installed haze that doesn't say is older");
    }

    /// The zip the release makes, unpacked by the system's tar (GNU tar, on Linux,
    /// doesn't read zips).
    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn a_zip_is_unpacked() {
        let dir = scratch("untar");
        let made = dir.join("made");
        std::fs::create_dir_all(made.join("haze-9.9.9-windows-x64")).unwrap();
        write(&made.join("haze-9.9.9-windows-x64"), &[("haze.exe", "x"), ("swscale-9.dll", "x")]);
        let zip = dir.join("haze.zip");
        let tar = if cfg!(windows) {
            PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join(r"System32\tar.exe")
        } else {
            PathBuf::from("tar")
        };
        let made_zip = std::process::Command::new(tar).args(["-a", "-c", "-f"]).arg(&zip).arg("-C").arg(&made).arg(".").status().unwrap();
        assert!(made_zip.success());
        let folder = dir.join("haze");
        let exe = place(&std::fs::read(&zip).unwrap(), &folder).unwrap();
        assert_eq!(exe, folder.join("haze.exe"));
        assert_eq!(listed(&folder), ["haze.exe", "swscale-9.dll"]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn haze_open_is_not_replaced() {
        use std::os::windows::fs::OpenOptionsExt;
        let folder = scratch("open");
        write(&folder, &[("haze.exe", "running")]);
        // Shared for reading only, as a running program's file is.
        let open = std::fs::OpenOptions::new().read(true).share_mode(1).open(folder.join("haze.exe")).unwrap();
        assert!(place(b"not read", &folder).unwrap_err().starts_with("haze is open"));
        drop(open);
        assert_eq!(listed(&folder), ["haze.exe"], "left as it was");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn a_shortcut_is_written_and_a_program_says_its_version() {
        let at = std::env::temp_dir().join(format!("haze-test-{:016x}.lnk", fastrand::u64(..)));
        sys::shortcut(&at, &std::env::current_exe().unwrap()).unwrap();
        assert!(at.exists());
        std::fs::remove_file(at).unwrap();
        // build.rs gives this test program haze's version, as it does haze.exe.
        let version = sys::file_version(&std::env::current_exe().unwrap());
        assert_eq!(version.as_deref(), Some(env!("CARGO_PKG_VERSION")));
        assert_eq!(sys::file_version(Path::new("no-such.exe")), None);
    }
}
