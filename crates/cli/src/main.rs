mod install;
mod terminal;

use gpui_ui_registry as registry;
use std::{env, error::Error, fs, path::Path, process::ExitCode};

const HELP: &str =
    "gpui-ui new [directory] [--template minimal|counter|single-window|multi-window|tui]
gpui-ui add <name> [name ...]
gpui-ui list";

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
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
        ["list"] => {
            terminal::header();
            terminal::group(
                "Templates",
                &["minimal", "counter", "single-window", "multi-window", "tui"],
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
        ["new"] => {
            let Some((dir, template)) = terminal::choose()? else {
                return Ok(());
            };
            scaffold(Path::new(&dir), template)?;
        }
        ["new", dir] if !dir.starts_with('-') => scaffold(Path::new(dir), "minimal")?,
        ["new", dir, "--template", template] => scaffold(Path::new(dir), template)?,
        ["add", names @ ..] if !names.is_empty() => install::add(Path::new("."), names)?,
        _ => return Err(format!("invalid command\n{HELP}").into()),
    }
    Ok(())
}

fn scaffold(root: &Path, template: &str) -> Result<()> {
    let view = match template {
        "tui" => registry::TUI,
        "minimal" => registry::MINIMAL,
        "counter" => registry::COUNTER,
        "single-window" | "multi-window" => registry::WORKSPACE,
        _ => {
            return Err(
                format!("unknown template '{template}' (choose minimal, counter, single-window, multi-window or tui)").into(),
            );
        }
    };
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

    terminal::header();
    let mut progress = terminal::Progress::start("Creating package");
    fs::create_dir(root).map_err(|e| format!("cannot create {}: {e}", root.display()))?;
    let src = root.join("src");
    fs::create_dir(&src)?;
    let manifest = if template == "tui" {
        registry::TUI_MANIFEST
    } else {
        registry::MANIFEST
    };
    fs::write(root.join("Cargo.toml"), manifest.replace("{{name}}", name))?;
    fs::write(root.join(".gitignore"), "/target\n")?;
    progress.stage("Writing application source");
    if template == "tui" {
        fs::write(src.join("main.rs"), view)?;
        drop(progress);
        terminal::created(root, name, template);
        return Ok(());
    }
    fs::create_dir(src.join("components"))?;
    let desktop = matches!(template, "single-window" | "multi-window");
    let main = match template {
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
    fs::write(src.join("main.rs"), main)?;
    fs::write(src.join("view.rs"), view)?;
    let dependencies: &[&str] = if desktop {
        &["block_workspace"]
    } else if template == "counter" {
        &["button"]
    } else {
        &[]
    };
    if !dependencies.is_empty() {
        progress.stage("Installing registry dependencies");
        install::install(root, dependencies, false)?;
    } else {
        fs::write(src.join("components/mod.rs"), "")?;
        fs::create_dir(src.join("primitives"))?;
        fs::write(src.join("primitives/mod.rs"), "")?;
    }
    drop(progress);
    terminal::created(root, name, template);
    Ok(())
}
