//! Local-only profile overrides: my banner and avatar, and my cosmetics. The module is in the core
//! (`rustcord_core::overrides`); only picking a file stays here, because checking that it is an
//! image needs this app's decoder.

pub use rustcord_core::overrides::*;

use rustcord_core::overrides::store_image;
use std::path::Path;

/// Validate `src` as an image (size limit + it must decode), copy it into the overrides folder
/// and return the new file name. Blocking (disk + decode): call off the UI thread or accept a
/// short pause on an explicit user action.
pub fn import_image(src: &Path, kind: Kind) -> Result<String, String> {
    let len = std::fs::metadata(src).map_err(|e| format!("cannot read file: {e}"))?.len();
    if len > MAX_FILE_BYTES {
        return Err(format!("file is larger than {} MB", MAX_FILE_BYTES / (1024 * 1024)));
    }
    let bytes = std::fs::read(src).map_err(|e| format!("cannot read file: {e}"))?;
    crate::cache::images::decode(&bytes, 64, false).map_err(|e| format!("not a supported image: {e}"))?;
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("img");
    store_image(kind, ext, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_rejects_non_images_and_oversize_files() {
        // Both fail before anything is written to the overrides folder.
        let dir = std::env::temp_dir().join(format!("rustcord-import-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let text = dir.join("notes.png");
        std::fs::write(&text, b"definitely not a png").unwrap();
        assert!(import_image(&text, Kind::Avatar).unwrap_err().starts_with("not a supported image"));
        let big = dir.join("big.gif");
        std::fs::File::create(&big).unwrap().set_len(MAX_FILE_BYTES + 1).unwrap();
        assert!(import_image(&big, Kind::Banner).unwrap_err().contains("larger than"));
        assert!(import_image(&dir.join("missing.gif"), Kind::Avatar).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
