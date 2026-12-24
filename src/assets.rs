use std::borrow::Cow;
use std::sync::{Arc, OnceLock};

use gpui::{AssetSource, Image, ImageFormat, SharedString};

pub const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let icon = match path {
            "icons/shield-check.svg" => {
                include_bytes!("../assets/icons/shield-check.svg").as_slice()
            }
            "icons/key.svg" => include_bytes!("../assets/icons/key.svg").as_slice(),
            "icons/lock-keyhole.svg" => {
                include_bytes!("../assets/icons/lock-keyhole.svg").as_slice()
            }
            "icons/server.svg" => include_bytes!("../assets/icons/server.svg").as_slice(),
            "icons/settings.svg" => include_bytes!("../assets/icons/settings.svg").as_slice(),
            _ => return gpui_kit::assets::Assets.load(path),
        };
        Ok(Some(Cow::Borrowed(icon)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut paths = gpui_kit::assets::Assets.list(path)?;
        paths.extend(
            crate::ui::icons::IconName::ALL
                .iter()
                .map(|icon| icon.path())
                .filter(|icon_path| icon_path.starts_with(path))
                .map(SharedString::from),
        );
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

pub fn logo_image() -> Arc<Image> {
    static IMAGE: OnceLock<Arc<Image>> = OnceLock::new();
    IMAGE
        .get_or_init(|| Arc::new(Image::from_bytes(ImageFormat::Png, LOGO_PNG.to_vec())))
        .clone()
}
