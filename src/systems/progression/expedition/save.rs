//! One local field book. Runs intentionally start in a fresh procedural world.
use super::Book;
use crate::{
    components::{experience::Experience, hero::Hero},
    resources::{
        inventory::Inventory,
        settings::{persistence_enabled, settings_path},
    },
    states::GameState,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    thread::JoinHandle,
};

const VERSION: u32 = 1;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Record {
    version: u32,
    book: Book,
    pack: Inventory,
    experience: Experience,
}
impl Default for Record {
    fn default() -> Self {
        Self {
            version: VERSION,
            book: Book::default(),
            pack: Inventory::default(),
            experience: Experience::default(),
        }
    }
}
enum Read {
    Empty,
    Current(Record),
    Unknown,
    Broken,
}
fn read(path: &Path) -> Read {
    let bytes = match fs::read(path) {
        Ok(v) => v,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Read::Empty,
        Err(_) => return Read::Unknown,
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return Read::Broken;
    };
    if value
        .get("version")
        .is_some_and(|v| v.as_u64() != Some(u64::from(VERSION)))
    {
        return Read::Unknown;
    }
    let Ok(record) = serde_json::from_value::<Record>(value) else {
        return Read::Broken;
    };
    let x = record.experience;
    if x.level == 0
        || x.xp_to_next_level != Experience::calculate_xp_for_level(x.level.saturating_add(1))
        || x.current_xp >= x.xp_to_next_level
        || record.book.gear.iter().any(|r| *r > 3)
        || !record.book.friends.valid()
        || record.book.progress >= record.book.target()
    {
        return Read::Broken;
    }
    Read::Current(record)
}
fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = path.with_added_extension("part");
    let mut file = File::create(&temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(temp, path)
}
fn write(path: &Path, record: &Record) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(record)?;
    // Never rotate a broken primary over a valid backup or overwrite a future version.
    let backup = path.with_added_extension("bak");
    match read(path) {
        Read::Unknown => return Err(io::Error::other("unreadable or newer record")),
        Read::Current(old) => atomic_write(&backup, &serde_json::to_vec_pretty(&old)?)?,
        Read::Empty if !backup.exists() => atomic_write(&backup, &bytes)?,
        Read::Broken if !matches!(read(&backup), Read::Current(_)) => {
            return Err(io::Error::other("invalid primary and backup"));
        }
        _ => (),
    }
    atomic_write(path, &bytes)
}

#[derive(Resource)]
pub(crate) struct StartingXp(pub Experience);
#[derive(Resource)]
pub(crate) struct Slot {
    path: Option<PathBuf>,
    _guard: Option<File>,
    last: Record,
    job: Option<JoinHandle<io::Result<()>>>,
    elapsed: f32,
    pub message: &'static str,
    retry: bool,
}
impl Slot {
    fn disabled(reason: &'static str) -> Self {
        Self {
            path: None,
            _guard: None,
            last: Record::default(),
            job: None,
            elapsed: 0.,
            message: reason,
            retry: false,
        }
    }
    fn open(path: PathBuf) -> Self {
        let guard = path
            .parent()
            .and_then(|dir| fs::create_dir_all(dir).ok())
            .and_then(|_| {
                let file = OpenOptions::new()
                    .create(true)
                    .truncate(false)
                    .write(true)
                    .open(path.with_added_extension("lock"))
                    .ok()?;
                file.try_lock().ok()?;
                Some(file)
            });
        let (last, recovered) = match read(&path) {
            Read::Current(record) => (record, false),
            Read::Unknown => return Self::disabled("Save unreadable or newer  /  read only"),
            other => match read(&path.with_added_extension("bak")) {
                Read::Current(record) => (record, true),
                Read::Empty if matches!(other, Read::Empty) => (Record::default(), false),
                _ => return Self::disabled("Save damaged  /  read only"),
            },
        };
        let writable = guard.is_some();
        let message = if !writable {
            "Save locked  /  read only"
        } else if recovered {
            "Recovered backup"
        } else {
            "Autosave on"
        };
        Self {
            path: writable.then_some(path),
            _guard: guard,
            last,
            job: None,
            elapsed: 0.,
            message,
            retry: recovered,
        }
    }
    fn finish(&mut self) {
        if let Some(job) = self.job.take() {
            let result = job
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("save thread stopped")));
            self.finish_write(result);
        }
    }
    fn finish_write(&mut self, result: io::Result<()>) {
        self.retry = result.is_err();
        self.message = match result {
            Ok(()) => "Progress saved",
            Err(e) => {
                warn!("Cannot save field book: {e}");
                "Save failed  /  retrying"
            }
        };
    }
    fn persist(&mut self, data: Record, wait: bool) {
        if wait {
            self.finish();
        }
        if self.job.is_some() || (!self.retry && data == self.last) {
            return;
        }
        let Some(path) = self.path.clone() else {
            return;
        };
        self.last = data.clone();
        if wait {
            self.finish_write(write(&path, &data));
        } else {
            self.message = "Saving...";
            match std::thread::Builder::new()
                .name("field-book".into())
                .spawn(move || write(&path, &data))
            {
                Ok(handle) => self.job = Some(handle),
                Err(e) => self.finish_write(Err(e)),
            }
        }
    }
}
impl Drop for Slot {
    fn drop(&mut self) {
        self.finish();
    }
}
pub(super) fn install(app: &mut App) {
    let slot = if cfg!(test) || !persistence_enabled() {
        Slot::disabled("Preview  /  saving off")
    } else {
        Slot::open(settings_path("expedition.json"))
    };
    if slot.path.is_none() && !cfg!(test) && persistence_enabled() {
        warn!("{}", slot.message);
    }
    app.insert_resource(slot.last.book.clone())
        .insert_resource(slot.last.pack)
        .insert_resource(StartingXp(slot.last.experience))
        .insert_resource(slot)
        .add_systems(Last, autosave);
}
#[allow(clippy::too_many_arguments)]
fn autosave(
    mut slot: ResMut<Slot>,
    time: Res<Time<Real>>,
    state: Res<State<GameState>>,
    mut exit: MessageReader<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    book: Res<Book>,
    pack: Res<Inventory>,
    hero: Query<&Experience, With<Hero>>,
    mut toast: ResMut<super::Toast>,
) {
    let manual = keys.just_pressed(KeyCode::F5);
    if slot.path.is_none() {
        if manual {
            toast.small(slot.message);
        }
        return;
    }
    if slot.job.as_ref().is_some_and(JoinHandle::is_finished) {
        slot.finish();
    }
    slot.elapsed += time.delta_secs();
    let force = exit.read().next().is_some()
        || manual
        || state.is_changed() && matches!(state.get(), GameState::Paused | GameState::Settings)
        || *state.get() == GameState::Paused && (book.is_changed() || pack.is_changed());
    if !force && (slot.elapsed < 12. || slot.job.is_some()) {
        return;
    }
    let Ok(x) = hero.single() else { return };
    slot.elapsed = 0.;
    slot.persist(
        Record {
            version: VERSION,
            book: book.clone(),
            pack: *pack,
            experience: *x,
        },
        force,
    );
    if manual {
        toast.small(slot.message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn work() -> PathBuf {
        std::env::temp_dir()
            .join(format!(
                "heads-{}-{}",
                std::process::id(),
                rand::random::<u64>()
            ))
            .join("expedition.json")
    }
    fn cleanup(path: &Path) {
        for name in ["lock", "bak", "part"] {
            let _ = fs::remove_file(path.with_added_extension(name));
        }
        let _ = fs::remove_file(path);
        let _ = fs::remove_dir(path.parent().unwrap());
    }
    #[test]
    fn background_save_exit_and_recovery_keep_real_progress() {
        let path = work();
        let mut slot = Slot::open(path.clone());
        assert!(slot.path.is_some());
        assert!(Slot::open(path.clone()).path.is_none());
        let mut a = Record::default();
        a.pack.diamond = 3;
        assert!(
            a.book
                .friends
                .choose(super::super::friends::Friend::Glint, &mut a.pack)
        );
        a.book.gear[0] = 1;
        a.book.visited = 6;
        a.experience.add_xp(705);
        slot.persist(a.clone(), false);
        let mut next = a.clone();
        next.pack.iron = 50;
        slot.persist(next.clone(), true);
        drop(slot);
        assert_eq!(Slot::open(path.clone()).last, next);
        fs::write(&path, b"{").unwrap();
        let mut recovered = Slot::open(path.clone());
        assert_eq!(recovered.last, a);
        recovered.persist(a.clone(), true);
        drop(recovered);
        assert!(matches!(read(&path),Read::Current(r) if r==a));
        cleanup(&path);
    }
    #[test]
    fn old_books_without_companions_upgrade_and_invalid_ones_recover() {
        let path = work();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut obj = serde_json::to_value(Record::default()).unwrap();
        obj["book"].as_object_mut().unwrap().remove("friends");
        fs::write(&path, serde_json::to_vec(&obj).unwrap()).unwrap();
        assert!(matches!(read(&path),Read::Current(r) if r.book.friends==default()));
        for invalid in [
            serde_json::json!({"active":"Pip"}),
            serde_json::json!({"dives":4}),
            serde_json::json!({"pollen":6}),
        ] {
            obj["book"]["friends"] = invalid;
            fs::write(&path, serde_json::to_vec(&obj).unwrap()).unwrap();
            assert!(matches!(read(&path), Read::Broken));
        }
        cleanup(&path);
    }
    #[test]
    fn unknown_or_invalid_save_is_never_replaced_by_defaults() {
        let path = work();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        for contents in [r#"{"version":99}"#, "damaged"] {
            fs::write(&path, contents).unwrap();
            let mut slot = Slot::open(path.clone());
            assert!(slot.path.is_none());
            slot.persist(Record::default(), true);
            assert_eq!(fs::read_to_string(&path).unwrap(), contents);
        }
        let mut bad = Record::default();
        bad.book.gear[0] = 255;
        fs::write(&path, serde_json::to_vec(&bad).unwrap()).unwrap();
        assert!(matches!(read(&path), Read::Broken));
        cleanup(&path);
    }
}
