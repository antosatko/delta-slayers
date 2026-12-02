//! Where the game keeps the files it writes: the quick-save, keybinds, and
//! the selected language.
//!
//! The folders are chosen once at startup, never from the working directory,
//! so the game works however it is launched:
//!
//! 1. `DELTA_SLAYERS_DATA` (an environment variable) names one folder for
//!    everything, for development and tests.
//! 2. Portable mode: a file named `portable` next to the executable keeps
//!    everything in `user-data/` beside it, for a copy on a USB stick.
//! 3. Otherwise the per-user folders of the platform (`directories`): on
//!    Windows `%APPDATA%\Delta Slayers\config` and `…\data`, on Linux
//!    `~/.config/delta-slayers` and `~/.local/share/delta-slayers`, on macOS
//!    `~/Library/Application Support/Delta Slayers`.
//!
//! Settings (keybinds, language) go in the config folder, saves in
//! `saves/` under the data folder. Writes go to a temporary file that then
//! replaces the old one, and the previous version is kept as `.bak`, so a
//! crash while saving cannot leave a broken file. Files that earlier
//! versions wrote to the working directory are moved over on first start.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

use bevy::prelude::*;
use directories::ProjectDirs;

/// Environment variable that overrides the data folder.
const DATA_DIR_VARIABLE: &str = "DELTA_SLAYERS_DATA";
/// A file with this name next to the executable turns on portable mode.
const PORTABLE_MARKER: &str = "portable";
/// The folder portable mode keeps its files in, next to the executable.
const PORTABLE_FOLDER: &str = "user-data";

/// A file the game keeps between runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataFile {
    QuickSave,
    Keybinds,
    Language,
    /// Player settings (`PlayerSettings`), such as camera and UI scale.
    Settings,
}

impl DataFile {
    /// Files that earlier versions wrote to the working directory. Settings
    /// came after the move to per-user folders, so it has no legacy file.
    const LEGACY: [Self; 3] = [Self::QuickSave, Self::Keybinds, Self::Language];

    /// Where earlier versions wrote this file, relative to the working
    /// directory.
    const fn legacy_name(self) -> &'static str {
        match self {
            Self::QuickSave => "save.txt",
            Self::Keybinds => "keybinds.txt",
            Self::Language => "language.txt",
            Self::Settings => "settings.txt",
        }
    }
}

/// How the data folders were chosen, for the startup log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageMode {
    Variable,
    Portable,
    User,
    /// No per-user folder could be found; the working directory is used.
    WorkingDirectory,
}

/// The folders the game writes to. Inserted before any plugin reads files.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Storage {
    config: PathBuf,
    data: PathBuf,
    mode: StorageMode,
}

impl Storage {
    /// Everything in one folder, as with `DELTA_SLAYERS_DATA` or in tests.
    pub fn in_folder(folder: impl Into<PathBuf>) -> Self {
        let folder = folder.into();
        Self {
            config: folder.clone(),
            data: folder,
            mode: StorageMode::Variable,
        }
    }

    /// Chooses the folders as described in the module documentation.
    pub fn resolve() -> Self {
        if let Some(folder) = env::var_os(DATA_DIR_VARIABLE).filter(|value| !value.is_empty()) {
            return Self::in_folder(folder);
        }
        let exe_dir = env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_path_buf));
        if let Some(exe_dir) = exe_dir.filter(|dir| dir.join(PORTABLE_MARKER).exists()) {
            return Self {
                mode: StorageMode::Portable,
                ..Self::in_folder(exe_dir.join(PORTABLE_FOLDER))
            };
        }
        match ProjectDirs::from("", "", "Delta Slayers") {
            Some(dirs) => Self {
                config: dirs.config_dir().to_path_buf(),
                data: dirs.data_dir().to_path_buf(),
                mode: StorageMode::User,
            },
            None => Self {
                mode: StorageMode::WorkingDirectory,
                ..Self::in_folder(".")
            },
        }
    }

    pub fn mode(&self) -> StorageMode {
        self.mode
    }

    pub fn path(&self, file: DataFile) -> PathBuf {
        match file {
            DataFile::QuickSave => self.data.join("saves").join("quicksave.txt"),
            DataFile::Keybinds => self.config.join("keybinds.txt"),
            DataFile::Language => self.config.join("language.txt"),
            DataFile::Settings => self.config.join("settings.txt"),
        }
    }

    /// The file's contents, or `None` if it does not exist yet.
    pub fn read(&self, file: DataFile) -> io::Result<Option<String>> {
        read_optional(&self.path(file))
    }

    /// The previous version of the file, kept by `write`.
    pub fn read_backup(&self, file: DataFile) -> io::Result<Option<String>> {
        read_optional(&backup_path(&self.path(file)))
    }

    /// Replaces the file safely: the new contents go to a temporary file
    /// first, the old file becomes the backup, then the temporary file takes
    /// its place. A crash leaves either the old or the new file, plus the
    /// backup.
    pub fn write(&self, file: DataFile, contents: &str) -> io::Result<()> {
        let path = self.path(file);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, contents)?;
        if path.exists() {
            fs::copy(&path, backup_path(&path))?;
        }
        fs::rename(&temporary, &path)
    }

    /// Moves files that earlier versions wrote to `legacy_dir` (the working
    /// directory) into these folders, unless the new file already exists.
    /// Returns the files moved.
    pub fn migrate_from(&self, legacy_dir: &Path) -> Vec<DataFile> {
        let mut moved = Vec::new();
        for file in DataFile::LEGACY {
            let old = legacy_dir.join(file.legacy_name());
            let new = self.path(file);
            if !old.is_file() || new.exists() || same_file(&old, &new) {
                continue;
            }
            let result = new
                .parent()
                .map_or(Ok(()), fs::create_dir_all)
                // Copy, then remove: rename fails across drives.
                .and_then(|()| fs::copy(&old, &new))
                .and_then(|_| fs::remove_file(&old));
            match result {
                Ok(()) => moved.push(file),
                Err(error) => warn!(
                    "Could not move {} to {}: {error}",
                    old.display(),
                    new.display()
                ),
            }
        }
        moved
    }
}

fn read_optional(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".bak");
    path.with_file_name(name)
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Chooses the folders, moves files from the working directory that earlier
/// versions wrote, and logs where files are kept.
pub(super) fn setup() -> Storage {
    let storage = Storage::resolve();
    if storage.mode() != StorageMode::WorkingDirectory {
        if let Ok(working_dir) = env::current_dir() {
            for file in storage.migrate_from(&working_dir) {
                info!(
                    "Moved {} to {}",
                    file.legacy_name(),
                    storage.path(file).display()
                );
            }
        }
    } else {
        warn!("No per-user data folder found; keeping game files in the working directory");
    }
    info!(
        "Game files: {} ({:?})",
        storage.path(DataFile::QuickSave).display(),
        storage.mode()
    );
    storage
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh, empty folder for one test.
    fn temporary_folder(name: &str) -> PathBuf {
        let folder = env::temp_dir().join(format!(
            "delta-slayers-storage-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn writing_keeps_the_previous_version_as_a_backup() {
        let storage = Storage::in_folder(temporary_folder("backup"));
        assert_eq!(storage.read(DataFile::QuickSave).unwrap(), None);

        storage.write(DataFile::QuickSave, "first").unwrap();
        storage.write(DataFile::QuickSave, "second").unwrap();

        assert_eq!(
            storage.read(DataFile::QuickSave).unwrap().as_deref(),
            Some("second")
        );
        assert_eq!(
            storage.read_backup(DataFile::QuickSave).unwrap().as_deref(),
            Some("first")
        );
        assert!(
            !storage
                .path(DataFile::QuickSave)
                .with_extension("tmp")
                .exists()
        );
    }

    #[test]
    fn legacy_files_move_once_and_never_overwrite() {
        let legacy = temporary_folder("legacy");
        let storage = Storage::in_folder(temporary_folder("target"));
        fs::write(legacy.join("save.txt"), "old save").unwrap();
        fs::write(legacy.join("language.txt"), "de").unwrap();
        storage.write(DataFile::Language, "en").unwrap();

        let moved = storage.migrate_from(&legacy);

        assert_eq!(moved, vec![DataFile::QuickSave]);
        assert_eq!(
            storage.read(DataFile::QuickSave).unwrap().as_deref(),
            Some("old save")
        );
        assert!(!legacy.join("save.txt").exists());
        // The newer file wins; the old one is left where it was.
        assert_eq!(
            storage.read(DataFile::Language).unwrap().as_deref(),
            Some("en")
        );
        assert!(legacy.join("language.txt").exists());
        assert!(storage.migrate_from(&legacy).is_empty());
    }

    #[test]
    fn saves_and_settings_have_their_own_files() {
        let storage = Storage::in_folder("root");
        assert_eq!(
            storage.path(DataFile::QuickSave),
            Path::new("root").join("saves").join("quicksave.txt")
        );
        assert_eq!(
            storage.path(DataFile::Keybinds),
            Path::new("root").join("keybinds.txt")
        );
        assert_eq!(
            storage.path(DataFile::Settings),
            Path::new("root").join("settings.txt")
        );
    }
}
