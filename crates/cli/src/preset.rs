use crate::Result;
use gpui_ui_registry as registry;
use std::{fs, path::Path};
use url::Url;

#[derive(serde::Serialize, serde::Deserialize, Default, Clone, Copy)]
pub struct Options {
    pub pointer: bool,
    pub rtl: bool,
    pub workspace: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Preset {
    pub options: Options,
    #[serde(alias = "mono", deserialize_with = "deserialize_font")]
    font: String,
    accent: String,
    radius: u8,
    spacing: u8,
    bars: bool,
    pub items: Vec<String>,
}

// Older gpui-ui.json files stored a boolean named mono.
fn deserialize_font<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<String, D::Error> {
    use serde::Deserialize;
    match serde_json::Value::deserialize(d)? {
        serde_json::Value::Bool(mono) => Ok(if mono { "mono" } else { "geist" }.into()),
        serde_json::Value::String(font)
            if registry::FONT_NAMES.iter().any(|&(id, _)| id == font) =>
        {
            Ok(font)
        }
        _ => Err(serde::de::Error::custom("unknown preset font")),
    }
}

impl Default for Preset {
    fn default() -> Self {
        Self {
            options: Options::default(),
            font: "geist".into(),
            accent: "3b82f6".into(),
            radius: 12,
            spacing: 16,
            bars: false,
            items: vec![],
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    font: String,
    accent: String,
    radius: u8,
    spacing: u8,
    chart: String,
    add: Vec<String>,
}

fn endpoint(input: &str) -> Result<(Url, String)> {
    let (mut url, id) = if input.contains("://") {
        let url = Url::parse(input)?;
        let id = url
            .path()
            .strip_prefix("/api/presets/")
            .or_else(|| url.path().strip_prefix("/create/"))
            .map(str::to_owned)
            .or_else(|| {
                if url.path().trim_end_matches('/') != "/create" {
                    return None;
                }
                url.query_pairs()
                    .find(|(k, _)| k == "preset")
                    .map(|(_, v)| v.into_owned())
            })
            .ok_or("expected a saved composer link")?;
        (url, id)
    } else {
        let base = std::env::var("GPUI_UI_URL").unwrap_or_else(|_| "http://localhost:3000".into());
        (Url::parse(&base)?, input.to_owned())
    };
    if id.len() != 24
        || !id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err("expected a 24-character preset ID".into());
    }
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if !(url.scheme() == "https" || (url.scheme() == "http" && local))
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("use HTTPS for remote presets or HTTP on localhost".into());
    }
    url.set_query(None);
    url.set_fragment(None);
    url.set_path(&format!("/api/presets/{id}"));
    Ok((url, id))
}

impl Preset {
    pub fn fetch(input: &str) -> Result<Self> {
        use sha2::{Digest, Sha256};
        let (url, id) = endpoint(input)?;
        let _progress = crate::terminal::Progress::start("Fetching saved theme");
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(15)))
            .max_redirects(0)
            .build()
            .into();
        let bytes = agent
            .get(url.as_str())
            .call()
            .map_err(|e| format!("unable to load preset {id} from {url}: {e}"))?
            .body_mut()
            .with_config()
            .limit(8192)
            .read_to_vec()?;
        if !format!("{:x}", Sha256::digest(&bytes)).starts_with(&id) {
            return Err("the downloaded preset does not match its ID".into());
        }
        Self::from_config(serde_json::from_slice(&bytes)?)
    }

    fn from_config(config: Config) -> Result<Self> {
        let Config {
            font,
            accent,
            radius,
            spacing,
            chart,
            add,
        } = config;
        if !registry::FONT_NAMES.iter().any(|&(id, _)| id == font)
            || !matches!(chart.as_str(), "bar" | "area")
            || !matches!(radius, 0 | 6 | 12 | 18)
            || !matches!(spacing, 10 | 16 | 20)
            || accent.len() != 6
            || !accent.bytes().all(|b| b.is_ascii_hexdigit())
            || add.len() > 128
        {
            return Err("invalid theme configuration".into());
        }
        let mut items = Vec::new();
        for name in add {
            if !registry::ITEMS
                .iter()
                .any(|item| item.group == "components" && item.name == name)
            {
                return Err(
                    format!("unknown component {name}. Update the CLI to use this preset").into(),
                );
            }
            if !items.contains(&name) {
                items.push(name);
            }
        }
        Ok(Self {
            options: Options::default(),
            font,
            accent,
            radius,
            spacing,
            bars: chart == "bar",
            items,
        })
    }

    fn assets(&self) -> (&'static str, Vec<(&'static str, &'static [u8])>) {
        registry::font_assets(&self.font).expect("validated preset font")
    }

    fn source(&self) -> String {
        let (family, assets) = self.assets();
        let mut includes = String::new();
        for (filename, _) in assets {
            if filename.ends_with(".ttf") {
                includes.push_str(&format!(
                    "        Cow::Borrowed(include_bytes!(\"../fonts/{filename}\") as &[u8]),\n"
                ));
            }
        }
        let Self {
            accent,
            radius,
            spacing,
            bars,
            options: Options { rtl, pointer, .. },
            ..
        } = self;
        format!(
            r#"use crate::primitives::theme::{{Design, Controls}};
use std::borrow::Cow;

pub fn configure(cx: &mut gpui::App) {{
    cx.text_system().add_fonts(vec![
{includes}    ]).expect("register preset fonts");
    cx.set_global(Design {{
        font: "{family}",
        accent: 0x{accent},
        radius: {radius}.0,
        spacing: {spacing}.0,
        bars: {bars},
    }});
    cx.set_global(Controls {{ rtl: {rtl}, pointer: {pointer} }});
}}
"#
        )
    }

    fn check_files(&self, root: &Path) -> Result<()> {
        for (name, bytes) in self.assets().1 {
            let path = root.join("fonts").join(name);
            if path.try_exists()? && fs::read(&path)? != bytes {
                return Err(format!("{} has local changes", path.display()).into());
            }
        }
        Ok(())
    }

    pub fn write(&self, root: &Path) -> Result<()> {
        fs::create_dir_all(root.join("fonts"))?;
        for (name, bytes) in self.assets().1 {
            let path = root.join("fonts").join(name);
            if !path.try_exists()? {
                fs::write(path, bytes)?;
            }
        }
        fs::write(root.join("src/gpui_preset.rs"), self.source())?;
        fs::write(
            root.join("gpui-ui.json"),
            serde_json::to_string_pretty(self)?,
        )?;
        Ok(())
    }

    pub fn apply(mut self, scope: &str) -> Result<()> {
        let root = if Path::new("app/gpui-ui.json").exists() && !Path::new("gpui-ui.json").exists()
        {
            Path::new("app")
        } else {
            Path::new(".")
        };
        let config = root.join("gpui-ui.json");
        let source = root.join("src/gpui_preset.rs");
        let entry = root.join("src/main.rs");
        if !entry.is_file() || !root.join("Cargo.toml").is_file() {
            return Err("run apply in a GPUI app package with src/main.rs".into());
        }
        let managed = config.try_exists()?;
        let old = if managed {
            let previous: Self = serde_json::from_slice(&fs::read(config)?)?;
            if previous.accent.len() != 6
                || !previous.accent.bytes().all(|b| b.is_ascii_hexdigit())
                || fs::read_to_string(&source)? != previous.source()
            {
                return Err(
                    "src/gpui_preset.rs has local edits. Merge the Theme snippet manually.".into(),
                );
            }
            previous
        } else {
            if source.try_exists()? {
                return Err("src/gpui_preset.rs already exists".into());
            }
            if scope != "full" {
                return Err("apply the full preset first to initialize gpui-ui.json".into());
            }
            Self::default()
        };
        self.options = old.options;
        match scope {
            "theme" => {
                self.font = old.font;
                self.items = old.items;
            }
            "fonts" => {
                let font = self.font;
                self = old;
                self.font = font;
            }
            "full" => {}
            _ => return Err("choose --only theme or --only fonts".into()),
        }
        self.check_files(root)?;
        let theme = root.join("src/primitives/theme.rs");
        if theme.try_exists()? && !fs::read_to_string(&theme)?.contains("pub struct Design ") {
            return Err(
                "update your theme primitive to include Design and Controls before applying".into(),
            );
        }
        if scope == "full" {
            let mut missing = self
                .items
                .iter()
                .map(String::as_str)
                .filter(|name| !root.join(format!("src/components/{name}.rs")).exists())
                .collect::<Vec<_>>();
            if !theme.try_exists()? {
                missing.push("theme");
            }
            if !missing.is_empty() {
                crate::install::install(root, &missing, true)?;
            }
        }
        if !managed {
            let mut main = fs::read_to_string(&entry)?;
            let declaration = crate::install::declarations(&entry, &["gpui_preset"])?;
            main.push_str(&declaration);
            let hook = "application().run(|cx: &mut App| {";
            if main.matches(hook).count() == 1 {
                main = main.replacen(
                    hook,
                    &format!("{hook}\n        gpui_preset::configure(cx);"),
                    1,
                );
            } else {
                println!("Call gpui_preset::configure(cx) once in your application startup.");
            }
            fs::write(entry, main)?;
        }
        self.write(root)?;
        crate::terminal::success(format_args!(
            "Applied {scope} preset to {}",
            source.display()
        ));
        Ok(())
    }
}
