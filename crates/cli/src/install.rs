use crate::{Result, terminal};
use gpui_ui_registry::{ITEMS, Item};
use std::{collections::HashSet, fs, io::Write, path::Path};
use toml_edit::{DocumentMut, Table, value};

fn resolve(
    name: &str,
    visiting: &mut HashSet<&'static str>,
    ordered: &mut Vec<&'static Item>,
) -> Result<()> {
    if ordered.iter().any(|item| item.name == name) {
        return Ok(());
    }
    let item = ITEMS
        .iter()
        .find(|item| item.name == name)
        .ok_or_else(|| format!("unknown registry item '{name}'. Run gpui-ui list"))?;
    if !visiting.insert(item.name) {
        return Err(format!("registry dependency cycle at {}", item.name).into());
    }
    for dependency in item.dependencies {
        resolve(dependency, visiting, ordered)?;
    }
    visiting.remove(item.name);
    ordered.push(item);
    Ok(())
}

// Parse declarations before appending so comments and unrelated modules stay intact.
pub(crate) fn declarations(path: &Path, names: &[&str]) -> Result<String> {
    let original = if path.try_exists()? {
        fs::read_to_string(path)?
    } else {
        String::new()
    };
    let file = syn::parse_file(&original).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut extra = String::new();
    for name in names {
        let existing = file.items.iter().find_map(|item| match item {
            syn::Item::Mod(m) if m.ident == *name => Some(m),
            _ => None,
        });
        if let Some(m) = existing {
            if m.content.is_some() || m.attrs.iter().any(|a| a.path().is_ident("path")) {
                return Err(format!(
                    "{} has a custom module '{name}'. Use manual installation",
                    path.display()
                )
                .into());
            }
            continue;
        }
        if extra.is_empty() && !original.is_empty() && !original.ends_with('\n') {
            extra.push('\n');
        }
        extra.push_str(&format!("pub mod {name};\n"));
    }
    Ok(extra)
}

pub fn add(root: &Path, requested: &[&str]) -> Result<()> {
    terminal::header();
    install(root, requested, true)
}

pub fn install(root: &Path, requested: &[&str], verbose: bool) -> Result<()> {
    let progress =
        verbose.then(|| terminal::Progress::start("Resolving components and dependencies"));
    let mut reused = Vec::new();
    let requested: Vec<_> = requested
        .iter()
        .map(|name| name.replace('-', "_"))
        .collect();
    let mut items = Vec::new();
    let mut visiting = HashSet::new();
    for name in &requested {
        resolve(name, &mut visiting, &mut items)?;
    }

    let src = root.join("src");
    let manifest = root.join("Cargo.toml");
    let entry = [src.join("lib.rs"), src.join("main.rs")]
        .into_iter()
        .find(|p| p.is_file())
        .ok_or("run add in a Cargo package with src/lib.rs or src/main.rs")?;
    let mut cargo = fs::read_to_string(&manifest)?.parse::<DocumentMut>()?;
    if !cargo.contains_key("package") {
        return Err("run add in a package, not a virtual workspace".into());
    }
    if !cargo.contains_key("dependencies") {
        cargo["dependencies"] = toml_edit::Item::Table(Table::new());
    }
    let mut changed = false;
    for (name, version) in std::iter::once(("gpui", "0.3"))
        .chain(items.iter().flat_map(|item| item.crates.iter().copied()))
    {
        if cargo["dependencies"].get(name).is_none() {
            cargo["dependencies"][name] = value(version);
            changed = true;
        }
    }

    // Check every requested item and module layout before writing any files.
    let mut sources = Vec::new();
    let mut modules = Vec::new();
    let mut groups = Vec::new();
    for group in ["primitives", "components"] {
        let dir = src.join(group);
        let mut names = Vec::new();
        for item in items.iter().filter(|item| item.group == group) {
            let path = dir.join(format!("{}.rs", item.name));
            if path.try_exists()? {
                if requested.iter().any(|n| n == item.name) || !path.is_file() {
                    return Err(format!("{} already exists", path.display()).into());
                }
                reused.push(path);
            } else {
                sources.push((path, item.source));
            }
            names.push(item.name);
        }
        if names.is_empty() {
            continue;
        }
        groups.push(group);
        let flat = src.join(format!("{group}.rs"));
        let nested = dir.join("mod.rs");
        if flat.try_exists()? && nested.try_exists()? {
            return Err(format!(
                "ambiguous module: {} and {}",
                flat.display(),
                nested.display()
            )
            .into());
        }
        let index = if flat.exists() { flat } else { nested };
        let extra = declarations(&index, &names)?;
        modules.push((index, extra));
    }
    let extra = declarations(&entry, &groups)?;
    modules.push((entry, extra));

    drop(progress);
    if verbose {
        for path in reused {
            terminal::success(format_args!("Reusing {}", path.display()));
        }
    }
    for (path, source) in sources {
        fs::create_dir_all(path.parent().unwrap())?;
        fs::File::create_new(&path)?.write_all(source.as_bytes())?;
        if verbose {
            terminal::success(format_args!("Added {}", path.display()));
        }
    }
    for (path, extra) in modules {
        if !extra.is_empty() {
            fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(&path)?
                .write_all(extra.as_bytes())?;
            if verbose {
                terminal::success(format_args!("Updated {}", path.display()));
            }
        }
    }
    if changed {
        fs::write(manifest, cargo.to_string())?;
        if verbose {
            terminal::success("Updated Cargo.toml dependencies");
        }
    }
    Ok(())
}
