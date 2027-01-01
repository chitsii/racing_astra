//! Finder can launch the game from any working directory, including a read-only volume.
use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

static BUNDLE: OnceLock<PathBuf> = OnceLock::new();

fn bundle_root(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    if dir.ends_with("Contents/MacOS") && dir.parent()?.parent()?.extension()? == "app" {
        Some(dir.parent()?.join("Resources"))
    } else {
        None
    }
}

fn complete(dir: &Path) -> bool {
    dir.join("assets/vela.car").is_file() && dir.join("shaders/common.wgsl").is_file()
}

pub fn initialize() -> crate::gpu::Result<()> {
    let exe = std::env::current_exe()?;
    if let Some(root) = bundle_root(&exe) {
        // Never fall back to unrelated files alongside a damaged .app.
        if !complete(&root) {
            return Err("アプリ内の素材が見つかりません。ZIP をもう一度展開してください。".into());
        }
        BUNDLE
            .set(root)
            .map_err(|_| "Duplicate resource initialization")?;
    } else if let Some(dir) = exe.ancestors().skip(1).take(4).find(|dir| complete(dir)) {
        // Preserve relative capture paths for the portable build and cargo run.
        std::env::set_current_dir(dir)?;
    } else if !complete(Path::new(".")) {
        return Err("assets / shaders フォルダーが見つかりません。ZIP をすべて展開してから起動してください。".into());
    }
    Ok(())
}

pub fn bundled() -> bool {
    BUNDLE.get().is_some()
}

pub fn path(relative: impl AsRef<Path>) -> PathBuf {
    match BUNDLE.get() {
        Some(root) => root.join(relative),
        None => relative.as_ref().to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundle_layout_survives_spaces_and_a_renamed_app() {
        let app = Path::new("/Volumes/外付け/星の道 ASTRA.app");
        assert_eq!(
            bundle_root(&app.join("Contents/MacOS/ASTRA")),
            Some(app.join("Contents/Resources"))
        );
        assert!(bundle_root(Path::new("/src/target/release/astra")).is_none());
        assert!(bundle_root(Path::new("/game/ASTRA.exe")).is_none());
    }
}
