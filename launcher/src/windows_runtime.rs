//! Keep the game's Windows executable path stable across installed versions.
//! A slot belongs to one game home; its lock is held until the child exits.
use sha2::{Digest, Sha256};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::sync::{Mutex, MutexGuard};
use std::{fs, io, path::Path, process::Command};

use crate::run_leases::SOURCE;
pub(crate) const SLOT: &str = "HORIZON_WINDOWS_RUNTIME_SLOT";

pub(crate) struct Guard {
    _slot: fs::File,
    _source: fs::File,
}

fn value<'a>(cmd: &'a Command, key: &str) -> Option<&'a std::ffi::OsStr> {
    cmd.get_envs().find(|(k, _)| *k == key).and_then(|(_, v)| v)
}

/// Called before adding a pre-launch command or wrapper, after applying the instance.
pub(crate) fn redirect(cmd: Command) -> Command {
    redirect_in(cmd, &crate::backend::data_dir().join("run"))
}

fn redirect_in(cmd: Command, root: &Path) -> Command {
    if value(&cmd, SOURCE).is_none() || value(&cmd, SLOT).is_some() {
        return cmd;
    }
    let home = value(&cmd, "HORIZON_HOME")
        .map(Path::new)
        .or(cmd.get_current_dir())
        .expect("the game command has a home");
    let home = fs::canonicalize(home).unwrap_or_else(|_| home.to_path_buf());
    let key = format!("{:x}", Sha256::digest(home.as_os_str().as_encoded_bytes()));
    let slot = root.join(key);
    let mut out = Command::new(slot.join("game").join(crate::backend::CLIENT));
    out.args(cmd.get_args());
    if let Some(dir) = cmd.get_current_dir() {
        out.current_dir(dir);
    }
    for (key, value) in cmd.get_envs() {
        match value {
            Some(value) => out.env(key, value),
            None => out.env_remove(key),
        };
    }
    out.env(SLOT, slot);
    out
}

/// One staging at a time in this launcher: Play waits for the one [`ahead`] is making instead of
/// finding its slot locked.
static STAGING: Mutex<()> = Mutex::new(());

fn staging() -> MutexGuard<'static, ()> {
    STAGING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Majestic: sets up the run folder of `source` for the game home `home` before Play is pressed,
/// and starts that copy once with `--help`, so the seconds of copying a version and of Windows'
/// virus scanner reading a program it has never seen pass while the player is still choosing.
/// Nothing is done while that instance runs.
pub fn ahead(source: &Path, home: &Path) -> io::Result<()> {
    let mut cmd = Command::new(source.join(crate::backend::CLIENT));
    cmd.current_dir(home).env("HORIZON_HOME", home);
    crate::run_leases::mark(&mut cmd, source);
    let cmd = redirect(cmd);
    let _staging = staging();
    let Some(guard) = prepare_in(&cmd, &crate::backend::data_dir().join("run"))? else {
        return Ok(());
    };
    let mut first = Command::new(cmd.get_program());
    first
        .arg("--help")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    crate::process::hide_console(&mut first);
    first.status()?;
    drop(guard);
    Ok(())
}

/// Prepare under an exclusive lock. Never fall back to a version-specific executable:
/// a locked or incomplete slot is an error, rather than another firewall identity.
pub(crate) fn prepare(cmd: &Command) -> io::Result<Option<Guard>> {
    let _staging = staging();
    prepare_in(cmd, &crate::backend::data_dir().join("run"))
}

fn prepare_in(cmd: &Command, root: &Path) -> io::Result<Option<Guard>> {
    let (Some(source), Some(slot)) = (value(cmd, SOURCE), value(cmd, SLOT)) else {
        return Ok(None);
    };
    let slot = Path::new(slot);
    let valid_key = slot
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.len() == 64 && n.bytes().all(|b| b.is_ascii_hexdigit()));
    if slot.parent() != Some(root) || !valid_key {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    stage(Path::new(source), slot).map(Some)
}

/// Shared claims on the units the staged game leases when it starts. It runs with no holder
/// and only locks units already registered, so the slot, its parents and the game folder
/// (new with the slot) must be registered by the launcher first, and held while it runs.
pub(crate) fn leases(
    cmd: &Command,
) -> Result<Vec<crate::run_leases::Claim>, crate::native_cache::Error> {
    let Some(slot) = value(cmd, SLOT) else {
        return Ok(Vec::new());
    };
    let game = Path::new(slot).join("game").join(crate::backend::CLIENT);
    crate::run_leases::game_units(cmd, &game)
}

fn plain_directory(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    // A replaced runtime slot or game folder must never redirect cleanup to player data.
    if fs::symlink_metadata(path)?.file_attributes() & 0x400 != 0 {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(())
}

const ERROR_SHARING_VIOLATION: i32 = 32;

/// The run folder is this instance's alone, and something still uses it.
fn still_running() -> io::Error {
    io::Error::new(
        io::ErrorKind::ResourceBusy,
        crate::i18n::tr("this instance is still running, or another Majestic launcher is using it. Close the game and any other launcher, then press Play again."),
    )
}

fn stage(source: &Path, slot: &Path) -> io::Result<Guard> {
    plain_directory(slot)?;
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(slot.join("run.lock"))?;
    // Held from Play until that game ends, by the launcher that started it.
    lock.try_lock().map_err(|error| match error {
        fs::TryLockError::WouldBlock => still_running(),
        fs::TryLockError::Error(error) => error,
    })?;
    // Retain the original exe's protection against deletion/rebuild while playing.
    let source_file = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(source.join(crate::backend::CLIENT))?;
    let game = slot.join("game");
    plain_directory(&game)?;
    // Windows refuses to open for writing the program of an orphaned game that still runs, even if
    // its launcher (and thus the advisory lock) has already exited.
    let client = game.join(crate::backend::CLIENT);
    match fs::OpenOptions::new().write(true).open(&client) {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) if error.raw_os_error() == Some(ERROR_SHARING_VIOLATION) => {
            return Err(still_running())
        }
        Err(error) => return Err(error),
    }
    // Runtime files (DLLs, native-data and native-mods.json) stay beside the exe.
    // --resources still names the installed version's own resources.
    //
    // A slot that already holds this version keeps the files that didn't change: copying hundreds
    // of megabytes at every Play took seconds, and the virus scanner reads each new copy again.
    // `copying` is there from the first change until everything is on the disk: a copy cut short
    // (or a computer switched off) is made again whole.
    let from = fs::canonicalize(source)?;
    let copying = slot.join("copying");
    let keeps = !copying.exists() && recorded_source(slot).as_ref() == Some(&from);
    let mut mirror = Mirror {
        copying: &copying,
        keeps,
        changed: false,
    };
    mirror.folder(source, &game, true)?;
    fs::write(slot.join("source.json"), serde_json::to_vec(&from)?)?;
    if mirror.changed {
        fs::remove_file(&copying)?;
    }
    Ok(Guard {
        _slot: lock,
        _source: source_file,
    })
}

/// The version the slot was last set up from.
fn recorded_source(slot: &Path) -> Option<std::path::PathBuf> {
    serde_json::from_slice(&fs::read(slot.join("source.json")).ok()?).ok()
}

/// Makes a folder the copy of another, touching only what differs.
struct Mirror<'a> {
    /// The mark of a copy under way.
    copying: &'a Path,
    /// Files with the size and date of the original are its copies already.
    keeps: bool,
    changed: bool,
}

impl Mirror<'_> {
    /// About to change something: the mark goes to the disk first.
    fn change(&mut self) -> io::Result<()> {
        if !self.changed {
            fs::File::create(self.copying)?.sync_all()?;
            self.changed = true;
        }
        Ok(())
    }

    fn folder(&mut self, from: &Path, to: &Path, top: bool) -> io::Result<()> {
        let mut names = Vec::new();
        for entry in fs::read_dir(from)? {
            let name = entry?.file_name();
            // A lease registry stays in the launcher's data folder: the game reads the nearest one
            // above it, and a copy in the slot would hide the one the launcher registered it in.
            // Windows folder names ignore case, so `Run-Leases` is that folder too.
            let stays = top
                && (name == ".local"
                    || ["run-leases", "run-records"]
                        .iter()
                        .any(|lease| name.eq_ignore_ascii_case(lease)));
            if !stays {
                names.push(name);
            }
        }
        for entry in fs::read_dir(to)? {
            let entry = entry?;
            let name = entry.file_name();
            let kept = names.contains(&name)
                && entry.file_type()?.is_dir() == from.join(&name).is_dir()
                && !entry.file_type()?.is_symlink();
            if kept {
                continue;
            }
            self.change()?;
            if entry.file_type()?.is_dir() {
                fs::remove_dir_all(entry.path())?;
            } else {
                fs::remove_file(entry.path())?;
            }
        }
        for name in names {
            let (from, to) = (from.join(&name), to.join(&name));
            if from.is_dir() {
                if !to.exists() {
                    self.change()?;
                    fs::create_dir(&to)?;
                }
                self.folder(&from, &to, false)?;
            } else if !(self.keeps && same_file(&from, &to)?) {
                self.change()?;
                // `fs::copy` (CopyFileEx) keeps the original's date, which `same_file` reads.
                fs::copy(&from, &to)?;
                fs::OpenOptions::new().write(true).open(&to)?.sync_all()?;
            }
        }
        Ok(())
    }
}

/// Whether `copy` has the size and date of `original`.
fn same_file(original: &Path, copy: &Path) -> io::Result<bool> {
    let Ok(copy) = fs::metadata(copy) else {
        return Ok(false);
    };
    let original = fs::metadata(original)?;
    Ok((original.file_size(), original.last_write_time())
        == (copy.file_size(), copy.last_write_time()))
}

pub(crate) fn in_use(source: &Path) -> bool {
    in_use_in(source, &crate::backend::data_dir().join("run"))
}

/// Whether a program in the version's own folder is running: `horizon-ctl` under the launcher's
/// MCP server, `horizon-server`, `horizon-prepare`. They start from there, not from a runtime
/// slot, and Windows refuses both to open a running image for writing and to delete it.
fn runs_program(dir: &Path) -> bool {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            let path = entry.path();
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
                && fs::OpenOptions::new()
                    .write(true)
                    .open(&path)
                    .is_err_and(|e| e.raw_os_error() == Some(ERROR_SHARING_VIOLATION))
        })
}

fn in_use_in(source: &Path, root: &Path) -> bool {
    if runs_program(source) {
        return true;
    }
    let source = fs::canonicalize(source).unwrap_or_else(|_| source.to_path_buf());
    let slots = match fs::read_dir(root) {
        Ok(slots) => slots,
        Err(e) => return e.kind() != io::ErrorKind::NotFound,
    };
    slots.filter_map(Result::ok).any(|slot| {
        if recorded_source(&slot.path()).as_ref() != Some(&source) {
            return false;
        }
        let Ok(lock) = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(slot.path().join("run.lock"))
        else {
            return true;
        };
        if lock.try_lock().is_err() {
            return true;
        }
        // If the launcher exited first, Windows still protects the running image.
        fs::OpenOptions::new()
            .write(true)
            .open(slot.path().join("game").join(crate::backend::CLIENT))
            .is_err()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_staged_game_finds_every_unit_it_leases_registered() {
        use horizon_platform::mod_package::{
            holder, locks::LockMode, runtime_leases::open_directory, runtime_leases::Registry,
            selection::LaunchArguments,
        };
        // A version, a runtime slot and lease files: the child gets a launcher home of its own.
        const ACTOR: &str = "HORIZON_STAGED_LEASES_TEST_ACTOR";
        if std::env::var_os(ACTOR).is_none() {
            let launcher_home = tempfile::tempdir().unwrap();
            let output = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--include-ignored",
                    "--exact",
                    "windows_runtime::tests::the_staged_game_finds_every_unit_it_leases_registered",
                    "--nocapture",
                ])
                .env(ACTOR, "1")
                .env("HORIZON_LAUNCHER_HOME", launcher_home.path())
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "{stdout}\n{stderr}");
            assert!(
                stdout.contains("test result: ok. 1 passed;"),
                "exact-name child did not run one test:\n{stdout}\n{stderr}"
            );
            return;
        }
        let data = crate::backend::data_dir();
        fs::create_dir_all(&data).unwrap();
        let home = tempfile::tempdir().unwrap();
        let version = format!("lease-slot-{}", std::process::id());
        let source = crate::backend::version_dir(&version);
        let resources = source.join(".local/horizon-client/26.3");
        fs::create_dir_all(&resources).unwrap();
        fs::copy(
            Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32/cmd.exe"),
            source.join(crate::backend::CLIENT),
        )
        .unwrap();
        fs::write(source.join(".installed"), b"").unwrap();
        let mut game = Command::new(source.join(crate::backend::CLIENT));
        game.current_dir(home.path())
            .env("HORIZON_HOME", home.path())
            .arg("--resources")
            .arg(&resources);
        crate::run_leases::mark(&mut game, &source);
        // What Play does: the launch wrap, then the preparation of the final command.
        let game = crate::launch::wrap(game, &crate::launch::Launch::default()).unwrap();
        let (game, runtime) = crate::backend::prepare_command(game).unwrap();

        // What the game does at start (`acquire_standalone`): lock each unit, creating none.
        let data = data.canonicalize().unwrap();
        let selection = LaunchArguments::for_command(&game).unwrap();
        let units = holder::lease_paths(
            Path::new(game.get_program()),
            &selection,
            &data,
            game.get_current_dir().unwrap(),
        )
        .unwrap();
        assert!(units.iter().any(|(unit, _)| unit.ends_with("game")));
        assert!(units
            .iter()
            .any(|(unit, _)| unit.ends_with(".local/horizon-client/26.3")));
        let registry = Registry::existing(&data).unwrap();
        let missing: Vec<_> = units
            .iter()
            .filter(|(unit, _)| {
                let directory = open_directory(unit).unwrap();
                registry.lock(&directory, LockMode::Shared).is_err()
            })
            .map(|(unit, _)| unit.display().to_string())
            .collect();
        drop(runtime);
        assert!(
            missing.is_empty(),
            "units the game cannot lease: {missing:?}"
        );
    }

    #[test]
    fn a_program_running_from_the_version_folder_keeps_it_in_use() {
        let root = std::env::temp_dir().join(format!("horizon-program-{}", std::process::id()));
        let version = root.join("version");
        fs::create_dir_all(&version).unwrap();
        let ctl = version.join("horizon-ctl.exe");
        fs::copy(
            Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32/cmd.exe"),
            &ctl,
        )
        .unwrap();
        // No game ever ran from it: no runtime slot names this version.
        let slots = root.join("run");
        assert!(!in_use_in(&version, &slots));
        let mut cmd = Command::new(&ctl);
        cmd.current_dir(&root).args(["/D", "/C", "set /p answer="]);
        crate::process::hide_console(&mut cmd);
        let mut child = cmd
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let running = child.try_wait().unwrap().is_none();
        let protected = in_use_in(&version, &slots);
        let _ = child.kill();
        child.wait().unwrap();
        assert!(running && protected);
        assert!(!in_use_in(&version, &slots));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_orphaned_process_keeps_its_runtime_and_source_version_protected() {
        let root = std::env::temp_dir().join(format!("horizon-orphan-{}", std::process::id()));
        let source = root.join("version");
        fs::create_dir_all(&source).unwrap();
        fs::copy(
            Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32/cmd.exe"),
            source.join(crate::backend::CLIENT),
        )
        .unwrap();
        let mut cmd = Command::new(source.join(crate::backend::CLIENT));
        cmd.current_dir(&root).args(["/D", "/C", "set /p answer="]);
        crate::run_leases::mark(&mut cmd, &source);
        let mut cmd = redirect_in(cmd, &root.join("run"));
        let guard = prepare_in(&cmd, &root.join("run")).unwrap().unwrap();
        crate::process::hide_console(&mut cmd);
        let mut child = cmd
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        drop(guard); // Simulate a launcher exiting before its game.
        let running = child.try_wait().unwrap().is_none();
        let protected = in_use_in(&source, &root.join("run"));
        let replacement = prepare_in(&cmd, &root.join("run"));
        let _ = child.kill();
        child.wait().unwrap();
        assert!(running && protected);
        // The launcher that held the lock is gone: Windows itself refuses the running file.
        assert_eq!(
            replacement.err().unwrap().kind(),
            io::ErrorKind::ResourceBusy
        );
        assert!(!in_use_in(&source, &root.join("run")));
        drop(prepare_in(&cmd, &root.join("run")).unwrap());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_version_folder_never_carries_a_lease_registry_into_the_slot() {
        // The game reads leases from the nearest folder above it with a `run-leases`, its own
        // first: a copied registry would hide the launcher's, which registered the slot (#21353).
        // Windows folder names ignore case, so `Run-Leases` is that folder too.
        for (leases, records) in [("run-leases", "run-records"), ("Run-Leases", "RUN-RECORDS")] {
            let root = std::env::temp_dir().join(format!(
                "horizon-slot-leases-{}-{leases}",
                std::process::id()
            ));
            let source = root.join("version");
            fs::create_dir_all(source.join(leases)).unwrap();
            fs::create_dir_all(source.join(records).join("record")).unwrap();
            fs::write(source.join(leases).join("gate"), "").unwrap();
            // Only the exact names are lease folders: one sharing their prefix is the version's.
            fs::create_dir_all(source.join("run-leases-extra")).unwrap();
            fs::write(source.join("run-leases-extra/keep"), "keep").unwrap();
            fs::write(source.join(crate::backend::CLIENT), "game").unwrap();
            fs::write(source.join("runtime.dll"), "runtime").unwrap();
            let home = root.join("home");
            fs::create_dir_all(&home).unwrap();
            let mut cmd = Command::new(source.join(crate::backend::CLIENT));
            cmd.current_dir(&home).env("HORIZON_HOME", &home);
            crate::run_leases::mark(&mut cmd, &source);
            let cmd = redirect_in(cmd, &root.join("run"));
            let guard = prepare_in(&cmd, &root.join("run")).unwrap().unwrap();
            let game = Path::new(cmd.get_program()).parent().unwrap();
            let names: Vec<_> = fs::read_dir(game)
                .unwrap()
                .map(|entry| entry.unwrap().file_name())
                .collect();
            let staged =
                game.join("runtime.dll").is_file() && game.join("run-leases-extra/keep").is_file();
            drop(guard);
            fs::remove_dir_all(root).unwrap();
            assert!(
                staged,
                "{leases}: the version's other files are staged: {names:?}"
            );
            assert!(
                !names.iter().any(|name| {
                    name.eq_ignore_ascii_case("run-leases")
                        || name.eq_ignore_ascii_case("run-records")
                }),
                "{leases}: a lease folder was copied into the slot: {names:?}"
            );
        }
    }

    #[test]
    fn versions_reuse_a_slot_keep_native_files_and_cannot_replace_a_running_game() {
        let root = std::env::temp_dir().join(format!("horizon-runtime-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let home = root.join("home");
        fs::create_dir_all(&home).unwrap();
        let command = |version: &str| {
            let source = root.join(version);
            fs::create_dir_all(source.join("native-data/mod")).unwrap();
            fs::write(source.join(crate::backend::CLIENT), version).unwrap();
            fs::write(source.join("native-data/mod/table"), version).unwrap();
            let mut cmd = Command::new(source.join(crate::backend::CLIENT));
            cmd.current_dir(&home)
                .env("HORIZON_HOME", &home)
                .arg("--offscreen");
            crate::run_leases::mark(&mut cmd, &source);
            redirect_in(cmd, &root.join("run"))
        };
        let first = command("v1");
        let lock = prepare_in(&first, &root.join("run")).unwrap().unwrap();
        assert!(in_use_in(&root.join("v1"), &root.join("run")));
        assert!(fs::remove_file(root.join("v1").join(crate::backend::CLIENT)).is_err());
        let game = Path::new(first.get_program()).parent().unwrap();
        fs::write(game.join("removed.dll"), "old").unwrap();
        let second = command("v2");
        assert_eq!(first.get_program(), second.get_program());
        let refused = prepare_in(&second, &root.join("run")).err().unwrap();
        assert_eq!(refused.kind(), io::ErrorKind::ResourceBusy);
        assert!(refused.to_string().contains("still running"), "{refused}");
        assert_eq!(fs::read_to_string(first.get_program()).unwrap(), "v1");
        drop(lock);
        assert!(!in_use_in(&root.join("v1"), &root.join("run")));
        let lock = prepare_in(&second, &root.join("run")).unwrap().unwrap();
        assert!(!in_use_in(&root.join("v1"), &root.join("run")));
        assert!(in_use_in(&root.join("v2"), &root.join("run")));
        assert_eq!(fs::read_to_string(second.get_program()).unwrap(), "v2");
        assert_eq!(
            fs::read_to_string(game.join("native-data/mod/table")).unwrap(),
            "v2"
        );
        assert!(!game.join("removed.dll").exists());
        // The same version again: what didn't change isn't copied (the copy below would be put
        // back otherwise), what changed is, and what the version no longer has goes.
        drop(lock);
        let table = game.join("native-data/mod/table");
        let date = fs::metadata(&table).unwrap().modified().unwrap();
        fs::write(&table, "xx").unwrap();
        fs::File::options()
            .write(true)
            .open(&table)
            .unwrap()
            .set_modified(date)
            .unwrap();
        fs::write(game.join("native-data/stray"), "stray").unwrap();
        fs::write(root.join("v2/new.dll"), "new").unwrap();
        drop(prepare_in(&second, &root.join("run")).unwrap());
        assert_eq!(fs::read_to_string(&table).unwrap(), "xx");
        assert!(!game.join("native-data/stray").exists());
        assert_eq!(fs::read_to_string(game.join("new.dll")).unwrap(), "new");
        // One cut short is made again whole.
        let slot = game.parent().unwrap();
        assert!(!slot.join("copying").exists());
        fs::write(slot.join("copying"), "").unwrap();
        let lock = prepare_in(&second, &root.join("run")).unwrap().unwrap();
        assert_eq!(fs::read_to_string(&table).unwrap(), "v2");
        assert!(!slot.join("copying").exists());
        assert_eq!(second.get_current_dir(), Some(home.as_path()));
        assert_eq!(second.get_args().collect::<Vec<_>>(), ["--offscreen"]);
        drop(lock);
        let unrelated = root.join("unrelated");
        fs::create_dir_all(&unrelated).unwrap();
        fs::write(unrelated.join("keep.txt"), "player data").unwrap();
        let mut injected = command("v3");
        injected.env(SLOT, &unrelated);
        assert!(prepare_in(&injected, &root.join("run")).is_err());
        assert_eq!(
            fs::read_to_string(unrelated.join("keep.txt")).unwrap(),
            "player data"
        );
        fs::remove_dir_all(root).unwrap();
    }
}
