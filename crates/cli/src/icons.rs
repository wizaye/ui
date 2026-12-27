use crate::{Result, terminal};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

const MAX_BYTES: u64 = 1024 * 1024;
const RAW: &str = "https://raw.githubusercontent.com";

struct Asset {
    path: PathBuf,
    url: Option<String>,
}

fn asset(spec: &str) -> Result<Asset> {
    let root = Path::new("");
    let slug = |s: &str| {
        !s.is_empty()
            && s.len() <= 100
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    };
    if !["lucide:", "phosphor:", "thesvg:"]
        .iter()
        .any(|prefix| spec.starts_with(prefix))
    {
        let file = Path::new(spec);
        let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if !slug(stem)
            || !file
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("svg"))
        {
            return Err(format!("expected lucide:name, phosphor:name[:weight], thesvg:slug[:variant] or a local name.svg, got {spec}").into());
        }
        return Ok(Asset {
            path: root.join(format!("custom/{stem}.svg")),
            url: None,
        });
    }
    let parts = spec.split(':').collect::<Vec<_>>();
    if !parts.iter().all(|s| slug(s)) {
        return Err(format!("invalid icon identifier: {spec}").into());
    }
    let (path, repo) = match parts.as_slice() {
        ["lucide", name] => (
            format!("lucide/{name}.svg"),
            format!("lucide-icons/lucide/main/icons/{name}.svg"),
        ),
        ["phosphor", name] | ["phosphor", name, _] => {
            let weight = parts.get(2).copied().unwrap_or("regular");
            if !matches!(
                weight,
                "regular" | "thin" | "light" | "bold" | "fill" | "duotone"
            ) {
                return Err("choose thin, light, regular, bold, fill or duotone".into());
            }
            let filename = if weight == "regular" {
                name.to_string()
            } else {
                format!("{name}-{weight}")
            };
            (
                format!("phosphor/{weight}/{name}.svg"),
                format!("phosphor-icons/core/main/assets/{weight}/{filename}.svg"),
            )
        }
        ["thesvg", name] | ["thesvg", name, _] => {
            let variant = parts.get(2).copied().unwrap_or("default");
            (
                format!("thesvg/{name}/{variant}.svg"),
                format!("glincker/thesvg/main/public/icons/{name}/{variant}.svg"),
            )
        }
        _ => return Err(format!("invalid icon identifier: {spec}").into()),
    };
    Ok(Asset {
        path: root.join(path),
        url: Some(format!("{RAW}/{repo}")),
    })
}

fn validate(bytes: &[u8]) -> Result<()> {
    if bytes.len() > MAX_BYTES as usize {
        return Err("SVG exceeds 1 MiB".into());
    }
    let xml = roxmltree::Document::parse(std::str::from_utf8(bytes)?)?;
    if xml.root_element().tag_name().name() != "svg" {
        return Err("expected an SVG document".into());
    }
    for node in xml.descendants().filter(|n| n.is_element()) {
        if matches!(node.tag_name().name(), "script" | "foreignObject" | "image")
            || node.attributes().any(|a| {
                a.name().starts_with("on") || (a.name() == "href" && !a.value().starts_with('#'))
            })
        {
            return Err(
                "use a standalone SVG without scripts, embedded images or external links".into(),
            );
        }
    }
    Ok(())
}

pub fn add(specs: &[&str]) -> Result<()> {
    terminal::header();
    let progress = terminal::Progress::start("Preparing icons");
    let mut files = BTreeMap::new();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .max_redirects(0)
        .build()
        .into();
    for &spec in specs {
        let Asset { path, url } = asset(spec)?;
        let bytes = if let Some(url) = url {
            agent
                .get(&url)
                .call()
                .map_err(|e| format!("could not download {spec}: {e}"))?
                .body_mut()
                .with_config()
                .limit(MAX_BYTES)
                .read_to_vec()?
        } else {
            let mut data = Vec::new();
            File::open(spec)
                .map_err(|e| format!("{spec}: {e}"))?
                .take(MAX_BYTES + 1)
                .read_to_end(&mut data)?;
            data
        };
        validate(&bytes).map_err(|e| format!("{spec}: {e}"))?;
        let provider = path.iter().next().unwrap().to_str().unwrap();
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let variant = path
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap();
        let mut name = match provider {
            "phosphor" if variant != "regular" => format!("{stem}_{variant}"),
            "thesvg" if stem != "default" => format!("{variant}_{stem}"),
            "thesvg" => variant.to_string(),
            _ => stem.to_owned(),
        }
        .replace('-', "_")
        .to_ascii_lowercase();
        if syn::parse_str::<syn::Ident>(&name).is_err() {
            name = format!("icon_{name}");
        }
        let module = files.entry(provider.to_owned()).or_insert_with(String::new);
        let data = std::str::from_utf8(&bytes)?;
        let mut hashes = String::from("#");
        while data.contains(&format!("\"{hashes}")) {
            hashes.push('#');
        }
        let body = if matches!(provider, "lucide" | "phosphor") {
            "super::Icon::new(DATA.as_bytes())"
        } else {
            "static IMAGE: std::sync::OnceLock<std::sync::Arc<gpui::Image>> = std::sync::OnceLock::new();\n    super::Icon::original(IMAGE.get_or_init(|| super::Icon::image(DATA.as_bytes())).clone())"
        };
        module.push_str(&format!("\npub fn {name}() -> super::Icon {{\n    const DATA: &str = r{hashes}\"{data}\"{hashes};\n    {body}\n}}\n"));
    }
    let wrapper = Path::new("src/components/icon.rs");
    let mut pending = Vec::new();
    for (provider, source) in &mut files {
        let file = wrapper.with_extension("").join(format!("{provider}.rs"));
        let mut names = std::collections::HashSet::new();
        let prev = if file.try_exists()? {
            fs::read_to_string(&file)?
        } else {
            String::new()
        };
        for item in syn::parse_file(&prev)?
            .items
            .into_iter()
            .chain(syn::parse_file(&source)?.items)
        {
            if let syn::Item::Fn(f) = item {
                if !names.insert(f.sig.ident.to_string()) {
                    return Err(format!("{provider}::{} already exists", f.sig.ident).into());
                }
            }
        }
        let license = match provider.as_str() {
            "lucide" => include_str!("../licenses/lucide.txt"),
            "phosphor" => include_str!("../licenses/phosphor.txt"),
            _ => "",
        };
        if prev.is_empty() && !license.is_empty() {
            source.insert_str(0, &format!("/*\n{}\n*/\n", license.trim()));
        }
        pending.push(file);
    }
    let providers = files.keys().map(String::as_str).collect::<Vec<_>>();
    let extra = crate::install::declarations(wrapper, &providers)?;
    if !wrapper.try_exists()? {
        crate::install::install(Path::new("."), &["icon"], false)?;
    }
    fs::create_dir_all(wrapper.with_extension(""))?;
    drop(progress);
    for (path, source) in pending.iter().zip(files.values()) {
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?
            .write_all(source.as_bytes())?;
        terminal::success(format_args!("Updated {}", path.display()));
    }
    fs::OpenOptions::new()
        .append(true)
        .open(wrapper)?
        .write_all(extra.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_source_specific_names() {
        for (spec, suffix, file) in [
            ("lucide:rocket", "icons/rocket.svg", "lucide/rocket.svg"),
            (
                "phosphor:planet",
                "assets/regular/planet.svg",
                "phosphor/regular/planet.svg",
            ),
            (
                "phosphor:planet:duotone",
                "assets/duotone/planet-duotone.svg",
                "phosphor/duotone/planet.svg",
            ),
            (
                "thesvg:google",
                "public/icons/google/default.svg",
                "thesvg/google/default.svg",
            ),
            (
                "thesvg:brand:wordmark",
                "public/icons/brand/wordmark.svg",
                "thesvg/brand/wordmark.svg",
            ),
        ] {
            let item = asset(spec).unwrap();
            assert!(item.url.unwrap().ends_with(suffix));
            assert_eq!(item.path, Path::new(file));
        }
    }

    #[test]
    fn rejects_invalid_sources_and_non_static_content() {
        for invalid in [
            "lucide:../file",
            "phosphor:x:heavy",
            "thesvg:x:../../a",
            "lucide:x:extra",
            "https://example.org/foo",
        ] {
            assert!(asset(invalid).is_err());
        }
        for invalid in [
            "<html/>",
            "<svg>",
            "<svg onload='run()'/>",
            "<svg><script/></svg>",
            "<svg><use href='file.svg'/></svg>",
        ] {
            assert!(validate(invalid.as_bytes()).is_err());
        }
        assert!(validate(&vec![0; MAX_BYTES as usize + 1]).is_err());
    }
}
