use std::{env, fs, path::PathBuf};

fn main() {
    generate_fonts();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut modules = String::new();
    let mut examples = String::new();
    let mut arms = String::new();
    let mut names = Vec::new();
    let mut items = String::new();
    let mut seen = std::collections::HashSet::new();
    for group in ["primitives", "components"] {
        modules.push_str(&format!("pub mod {group} {{\n"));
        let mut entries: Vec<_> = fs::read_dir(root.join(group))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                path.is_dir() && !path.file_name().unwrap().to_string_lossy().starts_with('.')
            })
            .collect();
        entries.sort();
        for dir in entries {
            let name = dir.file_name().unwrap().to_str().unwrap();
            assert!(
                name.starts_with(|c: char| c.is_ascii_lowercase())
                    && name
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
                "invalid registry module: {name}"
            );
            assert!(
                name != "index" && seen.insert(name.to_owned()),
                "duplicate or reserved registry name: {name}"
            );
            let source = dir.join(format!("{name}.rs"));
            let metadata: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(dir.join("registry.json")).unwrap())
                    .unwrap();
            let dependencies: Vec<String> =
                serde_json::from_value(metadata["registryDependencies"].clone())
                    .unwrap_or_else(|_| panic!("invalid registryDependencies for {name}"));
            let crates: std::collections::BTreeMap<String, String> = metadata
                .get("dependencies")
                .map(|deps| {
                    serde_json::from_value(deps.clone()).expect("invalid Cargo dependencies")
                })
                .unwrap_or_default();
            let crates: Vec<_> = crates.into_iter().collect();
            items.push_str(&format!(
                "Item {{ name: {name:?}, group: {group:?}, source: include_str!({source:?}), dependencies: &{dependencies:?}, crates: &{crates:?} }},\n"
            ));
            modules.push_str(&format!("#[path = {source:?}] pub mod {name};\n"));
            if group == "components" {
                let example = dir.join("example.rs");
                examples.push_str(&format!("#[path = {example:?}] pub mod {name};\n"));
                names.push(name.to_owned());
                arms.push_str(&format!(
                    "{name:?} => super::open::<examples::{name}::View>(cx, on_frame),\n"
                ));
                if let Some(demos) = metadata["demos"].as_array() {
                    for demo in demos {
                        let id = demo["id"].as_str().expect("demo id");
                        assert!(
                            !id.is_empty()
                                && id.bytes().all(|c| c.is_ascii_lowercase() || c == b'_')
                        );
                        let key = format!("{name}/{id}");
                        assert!(!names.contains(&key), "duplicate demo {key}");
                        let snippet = dir.join("demos").join(format!("{id}.rs"));
                        arms.push_str(&format!(
                            r#"
                            "{key}" => super::open_demo(cx, on_frame, |window, cx| {{
                                use crate::components::{name}::*;
                                use gpui::prelude::*;
                                let _ = (&window, &cx);
                                include!({snippet:?}).into_any_element()
                            }}),
                        "#
                        ));
                        names.push(key);
                    }
                }
            }
        }
        modules.push_str("}\n");
    }
    let output = format!(
        r#"
        #[cfg(feature = "starter")]
        pub const ITEMS: &[Item] = &[{items}];
        pub const EXAMPLES: &[&str] = &{names:?};
        #[cfg(feature = "preview")]
        mod catalog {{
            {modules}
            pub mod examples {{ {examples} }}
            pub fn open_example_with(name: &str, cx: &mut gpui::App, on_frame: fn()) {{
                match name {{ {arms} _ => panic!("unknown example: {{name}}") }}
            }}
        }}
        #[cfg(feature = "preview")]
        pub use catalog::*;
    "#
    );
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("catalog.rs"),
        output,
    )
    .unwrap();
}

fn generate_fonts() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fonts");
    println!("cargo:rerun-if-changed={}", root.display());
    let catalog: Vec<serde_json::Value> =
        serde_json::from_slice(&fs::read(root.join("catalog.json")).unwrap()).unwrap();
    let mut names = String::new();
    let mut assets = String::new();
    for entry in catalog {
        let id = entry["id"].as_str().unwrap();
        let family = entry["name"].as_str().unwrap();
        names.push_str(&format!("({id:?},{family:?}),"));
        assets.push_str(&format!("{id:?} => Some(({family:?}, vec!["));
        for file in entry["files"]
            .as_array()
            .unwrap()
            .iter()
            .chain([&entry["license"]])
        {
            let file = file.as_str().unwrap();
            let output = if file == "Geist-OFL.txt" {
                "OFL.txt"
            } else {
                file
            };
            assets.push_str(&format!(
                "({output:?},include_bytes!({:?}).as_slice()),",
                root.join(file)
            ));
        }
        assets.push_str("])),");
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("fonts.rs"),
        format!(
            r#"
        pub const FONT_NAMES: &[(&str,&str)] = &[{names}];
        #[cfg(feature="starter")]
        pub fn font_assets(id:&str)->Option<(&'static str,Vec<(&'static str,&'static [u8])>)> {{
            match id {{ {assets} _ => None }}
        }}
    "#
        ),
    )
    .unwrap();
}
