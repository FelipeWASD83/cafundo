//! Update from the GitHub releases of the repository, only when asked: finds the newest one,
//! downloads the .zip, checks the SHA-256 GitHub states, swaps the program and goes back by itself
//! if the new one does not open. Only the program and its `data` folder are touched: the progress lives elsewhere.

use sha2::{Digest, Sha256};
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

pub const REPO: &str = "FelipeWASD83/cafundo";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const EXE: &str = "Cafundo.exe";
const OLD: &str = "Cafundo.old.exe";
const FAILED: &str = "Cafundo.failed.exe";
const DATA: &str = "data";
const OLD_DATA: &str = "data.old";
const NEW_DATA: &str = "data.new";
const LARGEST: u64 = 100 * 1024 * 1024;
const DETACHED: u32 = 0x0000_0008 | 0x0000_0200;
const NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub notes: String,
    asset: String,
    digest: String,
}

/// Nothing here carries text from the network: what failed is all that is told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    Offline,
    NotFound,
    Refused,
    /// Missing or different checksum, or a package that is not what it says.
    Broken,
    CannotReplace,
}

fn numbers(v: &str) -> [u32; 3] {
    let mut parts = v.trim().trim_start_matches(['v', 'V']).split('.').map(|p| p.parse().unwrap_or(0));
    std::array::from_fn(|_| parts.next().unwrap_or(0))
}

pub fn newer(a: &str, b: &str) -> bool {
    numbers(a) > numbers(b)
}

fn get(url: &str, accept: &str) -> Result<Vec<u8>, Error> {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    // Nothing but GitHub is ever asked.
    if !url.starts_with("https://api.github.com/") {
        return Err(Error::Broken);
    }
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .https_only(true)
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_global(Some(Duration::from_secs(300)))
        .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
        .build()
        .new_agent();
    let request = agent.get(url).header("Accept", accept).header("User-Agent", format!("Cafundo/{VERSION}"));
    let answer = request.call().map_err(|_| Error::Offline)?;
    match answer.status().as_u16() {
        200 => {}
        404 => return Err(Error::NotFound),
        401 | 403 => return Err(Error::Refused),
        _ => return Err(Error::Offline),
    }
    let mut bytes = Vec::new();
    answer.into_body().into_reader().take(LARGEST).read_to_end(&mut bytes).map_err(|_| Error::Offline)?;
    Ok(bytes)
}

/// `None`: this is already the newest.
pub fn check() -> Result<Option<Release>, Error> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    read_release(&get(&url, "application/vnd.github+json")?)
}

fn read_release(json: &[u8]) -> Result<Option<Release>, Error> {
    let r: serde_json::Value = serde_json::from_slice(json).map_err(|_| Error::Broken)?;
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    let version = text(&r["tag_name"]).trim_start_matches(['v', 'V']).to_owned();
    if !newer(&version, VERSION) {
        return Ok(None);
    }
    let asset = r["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(".zip"))))
        .ok_or(Error::Broken)?;
    Ok(Some(Release { version, notes: text(&r["body"]), asset: text(&asset["url"]), digest: text(&asset["digest"]) }))
}

/// The program goes back in memory and the questions go to `data`, a folder that did not exist.
fn unpack(package: &[u8], digest: &str, data: &Path) -> Result<Vec<u8>, Error> {
    let expected = digest.strip_prefix("sha256:").ok_or(Error::Broken)?;
    let got: String = Sha256::digest(package).iter().map(|b| format!("{b:02x}")).collect();
    if !got.eq_ignore_ascii_case(expected) {
        return Err(Error::Broken);
    }
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(package)).map_err(|_| Error::Broken)?;
    let mut program = Vec::new();
    zip.by_name(EXE).map_err(|_| Error::Broken)?.take(LARGEST).read_to_end(&mut program).map_err(|_| Error::Broken)?;
    for n in 0..zip.len() {
        let file = zip.by_index(n).map_err(|_| Error::Broken)?;
        // Only names that stay inside the folder.
        let Some(inside) = file.enclosed_name().and_then(|p| p.strip_prefix(DATA).ok().map(Path::to_owned)) else { continue };
        if file.is_dir() || inside.as_os_str().is_empty() {
            continue;
        }
        let to = data.join(inside);
        let mut bytes = Vec::new();
        file.take(LARGEST).read_to_end(&mut bytes).map_err(|_| Error::Broken)?;
        to.parent().map(std::fs::create_dir_all).transpose().map_err(|_| Error::CannotReplace)?;
        std::fs::write(&to, bytes).map_err(|_| Error::CannotReplace)?;
    }
    if data.join("gerais").is_dir() { Ok(program) } else { Err(Error::Broken) }
}

fn marker(data: &Path) -> PathBuf {
    data.join("update-ok")
}

/// Packs the player added by hand are not in the package, and stay.
fn keep_own_packs(old: &Path, new: &Path) -> std::io::Result<()> {
    for e in std::fs::read_dir(old.join("pacotes"))?.flatten() {
        let to = new.join("pacotes").join(e.file_name());
        if e.path().is_dir() && !to.exists() {
            copy_folder(&e.path(), &to)?;
        }
    }
    Ok(())
}

fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)?.flatten() {
        let to = to.join(e.file_name());
        if e.path().is_dir() { copy_folder(&e.path(), &to)? } else { std::fs::copy(e.path(), to).map(|_| ())? }
    }
    Ok(())
}

/// Puts `new` in the place of `now`, which becomes `old`.
fn swap(now: &Path, new: &Path, old: &Path) -> std::io::Result<()> {
    if old.is_dir() { std::fs::remove_dir_all(old)? } else if old.exists() { std::fs::remove_file(old)? }
    std::fs::rename(now, old)?;
    std::fs::rename(new, now).inspect_err(|_| drop(std::fs::rename(old, now)))
}

/// On `Ok` the app must close: the new version is starting, watched by the old one.
/// `progress` is the folder of the save, where the two versions leave word for each other.
pub fn install(progress: &Path, release: &Release) -> Result<(), Error> {
    let exe = std::env::current_exe().map_err(|_| Error::CannotReplace)?;
    if exe.file_name().is_none_or(|n| n != EXE) {
        return Err(Error::CannotReplace);
    }
    let [data, new_data, old_data] = [DATA, NEW_DATA, OLD_DATA].map(|n| exe.with_file_name(n));
    let _ = std::fs::remove_dir_all(&new_data);
    let ready = get(&release.asset, "application/octet-stream").and_then(|p| unpack(&p, &release.digest, &new_data));
    let staged = exe.with_file_name("Cafundo.new.exe");
    let ready = ready.and_then(|program| {
        std::fs::write(&staged, &program).map_err(|_| Error::CannotReplace)?;
        // It has to run here, and be the version it says it is, before it takes the place of this one.
        let says = Command::new(&staged).arg("--version").creation_flags(NO_WINDOW).status().ok().and_then(|s| s.code());
        if says == Some(version_code(&release.version)) { Ok(()) } else { Err(Error::Broken) }
    });
    if let Err(e) = ready {
        let _ = std::fs::remove_file(&staged);
        let _ = std::fs::remove_dir_all(&new_data);
        return Err(e);
    }
    let _ = keep_own_packs(&data, &new_data);
    let old = exe.with_file_name(OLD);
    let _ = std::fs::remove_file(marker(progress));
    swap(&data, &new_data, &old_data).map_err(|_| Error::CannotReplace)?;
    if swap(&exe, &staged, &old).is_err() {
        let _ = swap(&data, &old_data, &new_data);
        return Err(Error::CannotReplace);
    }
    let started = Command::new(&exe).arg("--after-update").creation_flags(DETACHED).spawn();
    let watched = started
        .and_then(|child| Command::new(&old).args(["--watch-update", &child.id().to_string()]).creation_flags(DETACHED).spawn());
    if watched.is_err() {
        let _ = swap(&data, &old_data, &new_data);
        let _ = std::fs::remove_file(&exe);
        let _ = std::fs::rename(&old, &exe);
        return Err(Error::CannotReplace);
    }
    Ok(())
}

/// A program without console cannot print, so `--version` answers through its exit code.
pub fn version_code(v: &str) -> i32 {
    let [x, y, z] = numbers(v);
    (x * 10_000 + y * 100 + z) as i32
}

/// The new version calls this once its window is up.
pub fn started(data: &Path) {
    let _ = std::fs::write(marker(data), std::process::id().to_string());
}

/// Runs as the old program: puts itself back if the new one dies or never shows its window.
pub fn watch(data: &Path, pid: u32) {
    let start = Instant::now();
    loop {
        if std::fs::read_to_string(marker(data)).is_ok_and(|s| s.trim() == pid.to_string()) {
            return;
        }
        if !alive(pid) || start.elapsed() > Duration::from_secs(90) {
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    kill(pid);
    std::thread::sleep(Duration::from_secs(1));
    let Ok(old) = std::env::current_exe() else { return };
    let exe = old.with_file_name(EXE);
    let _ = std::fs::rename(&exe, old.with_file_name(FAILED));
    if old.with_file_name(OLD_DATA).is_dir() {
        let _ = swap(&old.with_file_name(DATA), &old.with_file_name(OLD_DATA), &old.with_file_name(NEW_DATA));
    }
    if std::fs::copy(&old, &exe).is_ok() {
        let _ = Command::new(&exe).creation_flags(DETACHED).spawn();
    }
}

/// What a finished update leaves behind.
pub fn clean(data: &Path) {
    if let Ok(exe) = std::env::current_exe() {
        for name in [OLD, FAILED, "Cafundo.new.exe"] {
            let _ = std::fs::remove_file(exe.with_file_name(name));
        }
        for name in [OLD_DATA, NEW_DATA] {
            let _ = std::fs::remove_dir_all(exe.with_file_name(name));
        }
    }
    let _ = std::fs::remove_file(marker(data));
}

fn alive(pid: u32) -> bool {
    use windows::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return false };
        let running = WaitForSingleObject(h, 0) == WAIT_TIMEOUT;
        let _ = CloseHandle(h);
        running
    }
}

fn kill(pid: u32) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, pid) {
            let _ = TerminateProcess(h, 1);
            let _ = CloseHandle(h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn package(files: &[(&str, &[u8])]) -> (Vec<u8>, String) {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, content) in files {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(content).unwrap();
        }
        let bytes = z.finish().unwrap().into_inner();
        let sum: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        (bytes, format!("sha256:{sum}"))
    }

    fn folder(name: &str) -> PathBuf {
        let f = std::env::temp_dir().join(format!("cafundo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&f);
        f
    }

    #[test]
    fn only_a_package_that_matches_is_accepted() {
        let f = folder("package");
        let (bytes, sum) = package(&[(EXE, b"program"), ("data/gerais/a.json", b"[]"), ("data/../../out.txt", b"x")]);
        assert_eq!(unpack(&bytes, &sum, &f).unwrap(), b"program");
        assert!(f.join("gerais/a.json").is_file() && !f.parent().unwrap().join("out.txt").exists());
        assert_eq!(unpack(&bytes, "", &f), Err(Error::Broken));
        assert_eq!(unpack(&bytes[1..], &sum, &f), Err(Error::Broken));
        let (bytes, sum) = package(&[("other.exe", b"program")]);
        assert_eq!(unpack(&bytes, &sum, &f), Err(Error::Broken));
        let _ = std::fs::remove_dir_all(f);
    }

    #[test]
    fn the_questions_change_and_own_packs_stay() {
        let f = folder("swap");
        for (path, text) in [("data/gerais/a", "old"), ("data/pacotes/mine/a", "mine"), ("data.new/gerais/a", "new"), ("data.new/pacotes/x/a", "x")] {
            std::fs::create_dir_all(f.join(path).parent().unwrap()).unwrap();
            std::fs::write(f.join(path), text).unwrap();
        }
        let read = |p: &str| std::fs::read_to_string(f.join(p)).unwrap_or_default();
        keep_own_packs(&f.join(DATA), &f.join(NEW_DATA)).unwrap();
        swap(&f.join(DATA), &f.join(NEW_DATA), &f.join(OLD_DATA)).unwrap();
        assert_eq!([read("data/gerais/a"), read("data/pacotes/mine/a"), read("data/pacotes/x/a")], ["new", "mine", "x"]);
        swap(&f.join(DATA), &f.join(OLD_DATA), &f.join(NEW_DATA)).unwrap();
        assert_eq!(read("data/gerais/a"), "old");
        let _ = std::fs::remove_dir_all(f);
    }

    #[test]
    fn versions_and_releases() {
        assert!(newer("1.10.0", "1.9.9") && newer("v2.0.0", "1.9.9") && !newer("1.0.0", "1.0.0"));
        assert_eq!(version_code("1.2.3"), 10203);
        let old = br#"{"tag_name":"v0.0.1","assets":[]}"#;
        assert!(read_release(old).unwrap().is_none());
        let new = br#"{"tag_name":"v99.0.0","body":"n","assets":[{"name":"a.zip","url":"u","digest":"sha256:0"}]}"#;
        assert_eq!(read_release(new).unwrap().unwrap().version, "99.0.0");
        assert_eq!(read_release(br#"{"tag_name":"v99.0.0","assets":[]}"#).err(), Some(Error::Broken));
    }

    #[test]
    fn only_github_is_asked() {
        assert_eq!(get("https://example.com/x", "").err(), Some(Error::Broken));
        assert_eq!(get("http://api.github.com/x", "").err(), Some(Error::Broken));
    }
}
