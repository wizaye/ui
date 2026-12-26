mod install;

use gpui_ui_registry as registry;
use std::{env, error::Error, fs, path::Path, process::ExitCode};

const HELP: &str = "gpui-ui new <directory> [--template minimal|counter]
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
        [] | ["--help" | "-h" | "help"] => println!("{HELP}"),
        ["list"] => {
            println!("Templates: minimal, counter");
            for (group, label) in [
                ("components", "Components"),
                ("theming", "Theming"),
                ("primitives", "Primitives"),
            ] {
                let names = registry::ITEMS
                    .iter()
                    .filter(|item| match item.name {
                        "theme_toggle" => group == "theming",
                        _ => item.group == group,
                    })
                    .map(|item| item.name)
                    .collect::<Vec<_>>();
                println!("{label}: {}", names.join(", "));
            }
        }
        ["new", dir] => scaffold(Path::new(dir), "minimal")?,
        ["new", dir, "--template", template] => scaffold(Path::new(dir), template)?,
        ["add", names @ ..] if !names.is_empty() => install::add(Path::new("."), names)?,
        _ => return Err(format!("invalid command\n{HELP}").into()),
    }
    Ok(())
}

fn scaffold(root: &Path, template: &str) -> Result<()> {
    let view = match template {
        "minimal" => registry::MINIMAL,
        "counter" => registry::COUNTER,
        _ => {
            return Err(
                format!("unknown template '{template}' (choose minimal or counter)").into(),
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

    fs::create_dir(root).map_err(|e| format!("cannot create {}: {e}", root.display()))?;
    let src = root.join("src");
    fs::create_dir_all(src.join("components"))?;
    fs::write(
        root.join("Cargo.toml"),
        registry::MANIFEST.replace("{{name}}", name),
    )?;
    fs::write(root.join(".gitignore"), "/target\n")?;
    fs::write(src.join("main.rs"), registry::MAIN)?;
    fs::write(src.join("view.rs"), view)?;
    if template == "counter" {
        install::add(root, &["button"])?;
    } else {
        fs::write(src.join("components/mod.rs"), "")?;
        fs::create_dir(src.join("primitives"))?;
        fs::write(src.join("primitives/mod.rs"), "")?;
    }
    println!(
        "Created {}. Run cargo run --manifest-path {}/Cargo.toml",
        root.display(),
        root.display()
    );
    Ok(())
}
