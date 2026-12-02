use anyhow::Result;
use gpui_kit::gpui::{AssetSource, SharedString};
use std::borrow::Cow;

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match path {
            "assets/logo.png" => Ok(Some(include_bytes!("../assets/logo.png").as_slice().into())),
            "themes/herzha-dark.json" => Ok(Some(
                include_bytes!("../themes/herzha-dark.json")
                    .as_slice()
                    .into(),
            )),
            _ => Ok(None),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        match path {
            "themes" => Ok(vec![SharedString::from("herzha-dark.json")]),
            _ => Ok(vec![]),
        }
    }
}
