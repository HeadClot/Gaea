//! The planet files in use, shared by every level that shows one.
//!
//! A file is read once, on a thread of its own, and again after it changed. If
//! the new version cannot be read, the last good one stays. [`ground`] is asked
//! every frame, so it never touches the disk.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use editor_task_queue::{ThreadRole, ThreadSpec, spawn_thread};
use terrain_world::{EXTENSION, Ground, Recipe};

/// Grounds kept for one file: one for each radius and seed it is used at.
const GROUNDS: usize = 64;

/// The project that is open, and the file as a component names it.
type Key = (String, String);

/// The radius' bits, and the seed.
type At = (u64, Option<u64>);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum State {
    /// Never read, or changed since.
    #[default]
    Old,
    Reading,
    /// Changed while it was being read, so what arrives is already old.
    ReadingOld,
    Read,
}

#[derive(Default)]
struct File {
    /// The last version that could be read.
    recipe: Option<Arc<Recipe>>,
    grounds: Vec<(At, Arc<Ground>)>,
    /// Why it could not be read.
    problem: Option<String>,
    state: State,
}

impl File {
    fn ground(&mut self, recipe: &Recipe, at: At) -> Arc<Ground> {
        if let Some((_, ground)) = self.grounds.iter().find(|(other, _)| *other == at) {
            return ground.clone();
        }
        let ground = Arc::new(Ground::new(recipe, f64::from_bits(at.0), at.1));
        if self.grounds.len() >= GROUNDS {
            self.grounds.remove(0);
        }
        self.grounds.push((at, ground.clone()));
        ground
    }

    fn changed(&mut self) {
        self.state = match self.state {
            State::Reading | State::ReadingOld => State::ReadingOld,
            State::Old | State::Read => State::Old,
        };
    }

    fn arrived(&mut self, read: Result<Recipe, String>) {
        match read {
            Ok(recipe) => {
                self.recipe = Some(Arc::new(recipe));
                self.grounds.clear();
                self.problem = None;
            }
            Err(problem) => self.problem = Some(problem),
        }
        self.state = match self.state {
            State::ReadingOld => State::Old,
            _ => State::Read,
        };
    }
}

/// What a component's planet is made of.
pub enum Answer {
    Ready(Arc<Recipe>, Arc<Ground>),
    /// Its file could not be read, so it is a bare ball.
    Failed(Arc<Recipe>, Arc<Ground>, String),
    /// Its file is being read.
    Waiting,
}

fn files() -> MutexGuard<'static, BTreeMap<Key, File>> {
    static FILES: OnceLock<Mutex<BTreeMap<Key, File>>> = OnceLock::new();
    FILES
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn bare() -> Arc<Recipe> {
    static BARE: OnceLock<Arc<Recipe>> = OnceLock::new();
    BARE.get_or_init(|| Arc::new(Recipe::bare())).clone()
}

fn key(asset: &str) -> Key {
    // A planet without a file is the same in every project.
    let project = if asset.is_empty() {
        String::new()
    } else {
        engine_state::get_project_path().unwrap_or_default()
    };
    (project, asset.to_owned())
}

/// The planet in `asset` at a radius, with another seed than the file's if one
/// is given. Without an asset it is a smooth ball. Starts reading the file if
/// it has to be, and never waits for it.
pub fn ground(asset: &str, radius: f64, seed: Option<u64>) -> Answer {
    let at = (radius.to_bits(), seed);
    let key = key(asset);
    let mut files = files();
    let file = files.entry(key.clone()).or_default();
    if asset.is_empty() {
        let recipe = bare();
        let ground = file.ground(&recipe, at);
        return Answer::Ready(recipe, ground);
    }
    let start = file.state == State::Old;
    if start {
        file.state = State::Reading;
    }
    let answer = match (file.recipe.clone(), file.problem.clone()) {
        (Some(recipe), _) => {
            let ground = file.ground(&recipe, at);
            Answer::Ready(recipe, ground)
        }
        (None, Some(problem)) => {
            let recipe = bare();
            let ground = file.ground(&recipe, at);
            Answer::Failed(recipe, ground, problem)
        }
        (None, None) => Answer::Waiting,
    };
    drop(files);
    if start {
        start_reading(key);
    }
    answer
}

/// Whether `asset` still has to be read, or read again.
pub fn is_waiting(asset: &str) -> bool {
    !asset.is_empty()
        && files()
            .get(&key(asset))
            .is_none_or(|file| file.state != State::Read)
}

/// Whether `path` is a planet file.
pub fn is_planet_file(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION))
}

/// The file at `path` was saved. Returns how many files in use that may be.
pub fn changed(path: &Path) -> usize {
    let name = |path: &Path| {
        path.file_name()
            .map(|name| name.to_string_lossy().to_lowercase())
    };
    let saved = name(path);
    let mut used = 0;
    // By name alone: a file read once too often costs less than knowing every
    // way to write its path.
    for ((_, asset), file) in files().iter_mut() {
        if !asset.is_empty() && name(Path::new(asset)) == saved {
            file.changed();
            used += 1;
        }
    }
    used
}

fn start_reading(key: Key) {
    let spec = ThreadSpec::new("terrain-read", ThreadRole::Io).owner("terrain");
    let for_thread = key.clone();
    let started = spawn_thread(spec, move || {
        let read = read(&for_thread);
        if let Err(problem) = &read {
            tracing::warn!("{problem}");
        }
        files().entry(for_thread).or_default().arrived(read);
    });
    if let Err(error) = started {
        let problem = format!("no thread to read the planet '{}': {error}", key.1);
        files().entry(key).or_default().arrived(Err(problem));
    }
}

fn read((project, asset): &Key) -> Result<Recipe, String> {
    profiling::profile_scope!("Terrain::read");
    let path = helio_component::subsystems::resolve_asset_path(Path::new(project), asset);
    let text = engine_fs::virtual_fs::read_to_string(&path).map_err(|error| error.to_string());
    let loaded =
        text.and_then(|text| terrain_world::from_text(&text).map_err(|error| error.to_string()));
    let loaded =
        loaded.map_err(|error| format!("the planet '{asset}' could not be read: {error}"))?;
    for note in &loaded.notes {
        tracing::warn!("the planet '{asset}': {note:?}");
    }
    Ok(loaded.recipe)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RADIUS: f64 = 5000.0;

    #[test]
    fn a_planet_without_a_file_is_a_smooth_ball() {
        let Answer::Ready(_, ground) = ground("", RADIUS, None) else {
            panic!("a bare planet needs no reading");
        };
        assert_eq!((ground.radius(), ground.range()), (RADIUS, [0.0; 2]));
        assert!(!is_waiting(""));
    }

    #[test]
    fn the_same_use_of_a_file_shares_its_ground() {
        let mut file = File::default();
        let recipe = Recipe::bare();
        let at = (RADIUS.to_bits(), None);
        let first = file.ground(&recipe, at);
        assert!(Arc::ptr_eq(&first, &file.ground(&recipe, at)));
        assert!(!Arc::ptr_eq(&first, &file.ground(&recipe, (at.0, Some(4)))));
        for seed in 0..200 {
            file.ground(&recipe, (at.0, Some(seed)));
        }
        assert_eq!(file.grounds.len(), GROUNDS);
    }

    #[test]
    fn a_version_that_cannot_be_read_leaves_the_last_good_one() {
        let mut file = File::default();
        file.arrived(Ok(Recipe::bare()));
        file.changed();
        assert!(file.state == State::Old);
        file.state = State::Reading;
        file.changed();
        file.arrived(Err("broken".into()));
        // Changed again while it was read: it has to be read once more.
        assert!(file.state == State::Old && file.recipe.is_some());
    }

    #[test]
    fn a_planet_file_is_known_by_its_extension() {
        assert!(is_planet_file(Path::new("assets/planets/Veyra.PLANET")));
        assert!(!is_planet_file(Path::new("assets/planets/veyra.json")));
    }
}
