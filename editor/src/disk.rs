//! Reading and writing the file. Everything here waits for the disk, so it only
//! runs in tasks.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

use engine_fs::virtual_fs;
use terrain_world::{Loaded, Recipe};

/// Tells whether a file is still the one that was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Print(u64);

impl Print {
    fn of(bytes: &[u8]) -> Self {
        let mut hasher = DefaultHasher::new();
        bytes.hash(&mut hasher);
        Self(hasher.finish())
    }
}

fn bytes(path: &Path) -> Result<Option<Vec<u8>>, String> {
    let there = virtual_fs::exists(path).map_err(|error| error.to_string())?;
    if !there {
        return Ok(None);
    }
    let read = virtual_fs::read_file(path);
    read.map(Some).map_err(|error| error.to_string())
}

fn read(bytes: Vec<u8>) -> Result<Loaded, String> {
    let text = String::from_utf8(bytes).map_err(|error| error.to_string())?;
    terrain_world::from_text(&text).map_err(|error| error.to_string())
}

pub(crate) fn open(path: &Path) -> Result<(Loaded, Print), String> {
    let bytes = bytes(path)?.ok_or("it is not there any more")?;
    let print = Print::of(&bytes);
    Ok((read(bytes)?, print))
}

/// What became of a file since it was read.
pub(crate) enum Look {
    Same,
    Gone,
    /// Somebody else wrote it. What they wrote may not be a planet.
    Changed(Print, Result<Loaded, String>),
}

pub(crate) fn look(path: &Path, base: Option<Print>) -> Result<Look, String> {
    let Some(bytes) = bytes(path)? else {
        return Ok(Look::Gone);
    };
    let print = Print::of(&bytes);
    Ok(if Some(print) == base {
        Look::Same
    } else {
        Look::Changed(print, read(bytes))
    })
}

/// How a save ended.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Saved {
    /// The file now holds the planet.
    Done(Print),
    /// Somebody else changed the file, so nothing was written.
    Changed(Print),
    Failed(String),
}

/// Writes the file whole, unless somebody changed it since `base`. It is left
/// alone when it holds this text already, and when nothing was `edited`: a file
/// written by hand then keeps its own layout.
pub(crate) fn save(path: &Path, recipe: &Recipe, base: Option<Print>, edited: bool) -> Saved {
    let (text, now) = match (terrain_world::to_text(recipe), bytes(path)) {
        (Ok(text), Ok(now)) => (text, now.map(|bytes| Print::of(&bytes))),
        (Err(error), _) => return Saved::Failed(error.to_string()),
        (_, Err(error)) => return Saved::Failed(error),
    };
    let ours = Print::of(text.as_bytes());
    match now {
        Some(now) if now == ours => return Saved::Done(ours),
        Some(now) if Some(now) != base => return Saved::Changed(now),
        Some(now) if !edited => return Saved::Done(now),
        // Unchanged, or gone.
        _ => {}
    }
    match virtual_fs::write_file_atomically(path, text.as_bytes()) {
        Ok(()) => Saved::Done(ours),
        Err(error) => Saved::Failed(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("planet_{name}_{}", std::process::id()));
        virtual_fs::create_dir_all(&folder).expect("a folder");
        folder
    }

    fn named(name: &str) -> Recipe {
        Recipe {
            name: name.to_owned(),
            ..Recipe::bare()
        }
    }

    #[test]
    fn a_save_never_replaces_what_someone_else_wrote() {
        let folder = folder("save");
        let path = folder.join("a.planet");
        let Saved::Done(base) = save(&path, &named("first"), None, true) else {
            panic!("a new file is written");
        };
        assert!(matches!(look(&path, Some(base)), Ok(Look::Same)));
        virtual_fs::write_file(&path, b"theirs").expect("writes");
        assert!(matches!(
            look(&path, Some(base)),
            Ok(Look::Changed(_, Err(_)))
        ));
        let Saved::Changed(theirs) = save(&path, &named("mine"), Some(base), true) else {
            panic!("it was replaced");
        };
        assert_eq!(virtual_fs::read_file(&path).expect("reads"), b"theirs");
        // Knowing about it, the designer may.
        let done = save(&path, &named("mine"), Some(theirs), true);
        assert!(matches!(done, Saved::Done(_)));
        assert_eq!(open(&path).expect("reads").0.recipe, named("mine"));
        virtual_fs::delete_path(&path).expect("deletes");
        assert!(matches!(look(&path, Some(theirs)), Ok(Look::Gone)));
        virtual_fs::delete_path(&folder).expect("deletes");
    }

    #[test]
    fn saving_without_an_edit_leaves_the_layout_of_the_file() {
        let folder = folder("same");
        let path = folder.join("a.planet");
        let by_hand = br#"{ "name": "Veyra" }"#;
        virtual_fs::write_file(&path, by_hand).expect("writes");
        let (loaded, print) = open(&path).expect("reads");
        let saved = save(&path, &loaded.recipe, Some(print), false);
        assert_eq!(saved, Saved::Done(print));
        assert_eq!(virtual_fs::read_file(&path).expect("reads"), by_hand);
        virtual_fs::delete_path(&folder).expect("deletes");
    }
}
