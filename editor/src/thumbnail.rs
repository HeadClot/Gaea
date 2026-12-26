//! The picture of a planet in the content browser.

use std::path::Path;

use terrain_design::picture;

/// How many dots it is wide and high.
const SIZE: usize = 256;

/// Reads the file, so never on the thread that draws.
pub fn of_file(path: &Path) -> Option<image::RgbaImage> {
    let text = engine_fs::virtual_fs::read_to_string(path).ok()?;
    let recipe = terrain_world::from_text(&text).ok()?.recipe;
    let size = u32::try_from(SIZE).ok()?;
    image::RgbaImage::from_raw(size, size, picture::globe(&recipe, SIZE))
}
