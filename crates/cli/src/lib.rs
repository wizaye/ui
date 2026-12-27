mod icons;
mod install;
mod preset;
mod terminal;

use gpui_ui_registry as registry;
use std::{error::Error, fs, path::Path, process::ExitCode};

const HELP: &str = "cargo gpui-ui new    Open the interactive setup wizard
cargo gpui-ui init <directory> [--preset <id-or-url>] [--template dashboard|single-window|multi-window|counter] [--workspace] [--pointer] [--rtl]
cargo gpui-ui apply --preset <id-or-url> [--only theme|fonts]
gpui-ui new [directory] [--template minimal|counter|single-window|multi-window|dashboard|tui]
gpui-ui add <name> [name ...]
gpui-ui icons add <lucide:name | phosphor:name[:weight] | thesvg:slug[:variant] | file.svg> ...
gpui-ui list";

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn cli(args: impl Iterator<Item = String>) -> ExitCode {
    let args: Vec<_> = args.collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("gpui-ui: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[&str]) -> Result<()> {
    match args {
        [] | ["--help" | "-h" | "help"] => {
            terminal::header();
            println!("{HELP}");
        }
        ["icons", "add", specs @ ..] if !specs.is_empty() => icons::add(specs)?,
        ["list"] => {
            terminal::header();
            terminal::group(
                "Templates",
                &[
                    "minimal",
                    "counter",
                    "single-window",
                    "multi-window",
                    "tui",
                    "dashboard",
                ],
            );
            for (group, label) in [
                ("components", "Components"),
                ("blocks", "Blocks"),
                ("ai", "AI Components"),
                ("theming", "Theming"),
                ("primitives", "Primitives"),
            ] {
                let names = registry::ITEMS
                    .iter()
                    .filter(|item| match item.name {
                        "theme_toggle" => group == "theming",
                        name if name.starts_with("block_") => group == "blocks",
                        name if name.starts_with("ai_") => group == "ai",
                        _ => item.group == group,
                    })
                    .map(|item| item.name)
                    .collect::<Vec<_>>();
                terminal::group(label, &names);
            }
        }
        ["apply", "--preset", url] => preset::Preset::fetch(url)?.apply("full")?,
        [
            "apply",
            "--preset",
            url,
            "--only",
            scope @ ("theme" | "fonts"),
        ] => preset::Preset::fetch(url)?.apply(scope)?,
        [
            "init" | "create" | "customize" | "customise",
            dir,
            rest @ ..,
        ] => init(Path::new(dir), rest)?,
        ["new", dir, "--preset", url] => init(Path::new(dir), &["--preset", url])?,
        ["new" | "init" | "create"] => {
            let Some(setup) = terminal::choose()? else {
                return Ok(());
            };
            let path = Path::new(&setup.directory);
            if setup.features.is_empty() {
                scaffold(path, setup.template)?;
            } else {
                let mut args = vec!["--template", setup.template];
                args.extend(setup.features);
                init(path, &args)?;
            }
        }
        ["new", dir] if !dir.starts_with('-') => scaffold(Path::new(dir), "minimal")?,
        ["new", dir, "--template", template] => scaffold(Path::new(dir), template)?,
        ["add", names @ ..] if !names.is_empty() => install::add(Path::new("."), names)?,
        _ => return Err(format!("invalid command\n{HELP}").into()),
    }
    Ok(())
}

fn init(root: &Path, mut args: &[&str]) -> Result<()> {
    let mut template = "dashboard";
    let mut url = None;
    let mut options = preset::Options::default();
    while !args.is_empty() {
        match args {
            ["--preset", value, rest @ ..] if url.is_none() => {
                url = Some(*value);
                args = rest;
            }
            [
                "--template",
                value @ ("dashboard" | "single-window" | "multi-window" | "counter"),
                rest @ ..,
            ] => {
                template = value;
                args = rest;
            }
            ["--workspace", rest @ ..] => {
                options.workspace = true;
                args = rest;
            }
            ["--pointer", rest @ ..] => {
                options.pointer = true;
                args = rest;
            }
            ["--rtl", rest @ ..] => {
                options.rtl = true;
                args = rest;
            }
            _ => return Err(format!("invalid init options\n{HELP}").into()),
        }
    }
    let mut preset = url
        .map(preset::Preset::fetch)
        .transpose()?
        .unwrap_or_default();
    preset.options = options;
    create(root, template, Some(preset))
}

fn scaffold(root: &Path, template: &str) -> Result<()> {
    create(
        root,
        template,
        (template == "dashboard").then(preset::Preset::default),
    )
}

fn package_name(root: &Path) -> Result<&str> {
    let name = root
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("expected a new directory name")?;
    if !name.starts_with(|c: char| c.is_ascii_alphabetic())
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        || matches!(
            name,
            "test" | "build" | "deps" | "examples" | "incremental" | "gpui" | "gpui_platform"
        )
    {
        return Err(format!("invalid or reserved package name '{name}'").into());
    }

    Ok(name)
}

fn create(root: &Path, template: &str, preset: Option<preset::Preset>) -> Result<()> {
    let view = match template {
        "dashboard" => "pub use crate::components::block_dashboard::Dashboard as View;\n",
        "tui" => registry::TUI,
        "minimal" => registry::MINIMAL,
        "counter" => registry::COUNTER,
        "single-window" | "multi-window" => registry::WORKSPACE,
        _ => {
            return Err(
                format!("unknown template '{template}' (choose minimal, counter, single-window, multi-window, dashboard or tui)").into(),
            );
        }
    };
    let name = package_name(root)?;

    let mut progress = terminal::Progress::start("Creating package");
    fs::create_dir(root).map_err(|e| format!("cannot create {}: {e}", root.display()))?;
    let destination = root;
    let app = root.join("app");
    let workspace = preset.as_ref().is_some_and(|p| p.options.workspace);
    let root = if workspace {
        fs::write(
            root.join("Cargo.toml"),
            "[workspace]\nresolver = \"3\"\nmembers = [\"app\"]\n",
        )?;
        fs::create_dir(&app)?;
        app.as_path()
    } else {
        root
    };
    let src = root.join("src");
    fs::create_dir(&src)?;
    let manifest = if template == "tui" {
        registry::TUI_MANIFEST
    } else {
        registry::MANIFEST
    };
    let manifest = if workspace {
        manifest.trim_start_matches("[workspace]\n").trim_start()
    } else {
        manifest
    };
    fs::write(root.join("Cargo.toml"), manifest.replace("{{name}}", name))?;
    fs::write(destination.join(".gitignore"), "/target\n")?;
    progress.stage("Writing application source");
    if template == "tui" {
        fs::write(src.join("main.rs"), view)?;
        drop(progress);
        terminal::created(destination, name, template);
        return Ok(());
    }
    fs::create_dir(src.join("components"))?;
    let main = match template {
        "dashboard" => registry::DASHBOARD.to_owned(),
        "multi-window" => {
            fs::write(src.join("windows.rs"), registry::WINDOWS)?;
            format!(
                "mod windows;\n{}",
                registry::DESKTOP.replace(
                    "let open_project = None;",
                    "let open_project = Some(windows::project_windows());"
                )
            )
        }
        "single-window" => registry::DESKTOP.to_owned(),
        _ => registry::MAIN.to_owned(),
    };
    let mut dependencies = match template {
        "single-window" | "multi-window" => vec!["block_workspace"],
        "counter" => vec!["button"],
        "dashboard" => vec!["block_dashboard"],
        _ => vec![],
    };
    let main = if let Some(preset) = &preset {
        preset.write(root)?;
        dependencies.extend(preset.items.iter().map(String::as_str));
        let hook = "application().run(|cx: &mut App| {";
        format!(
            "mod gpui_preset;\n{}",
            main.replacen(
                hook,
                &format!("{hook}\n        gpui_preset::configure(cx);"),
                1
            )
        )
    } else {
        main
    };
    fs::write(src.join("main.rs"), main)?;
    fs::write(src.join("view.rs"), view)?;
    if !dependencies.is_empty() {
        progress.stage("Installing registry dependencies");
        install::install(root, &dependencies, false)?;
    } else {
        fs::write(src.join("components/mod.rs"), "")?;
        fs::create_dir(src.join("primitives"))?;
        fs::write(src.join("primitives/mod.rs"), "")?;
    }
    drop(progress);
    terminal::created(destination, name, template);
    Ok(())
}
