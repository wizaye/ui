use std::{fs, path::Path, process::Command};

fn cli(cwd: &Path, args: &[&str], success: bool) {
    let output = Command::new(env!("CARGO_BIN_EXE_gpui-ui"))
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.success(), success, "{args:?}: {output:?}");
}

#[test]
fn minimal_then_add_preserves_local_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let app = tmp.path().join("my-app");
    cli(tmp.path(), &["new", "my-app"], true);
    let manifest = fs::read_to_string(app.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-app\""));
    assert!(!manifest.contains(".workspace"));
    let button = app.join("src/components/button.rs");
    assert!(!button.exists());
    cli(&app, &["add", "button"], true);
    assert_eq!(
        fs::read_to_string(&button).unwrap(),
        include_str!("../../registry/src/components/button/button.rs")
    );
    assert_eq!(
        fs::read_to_string(app.join("src/components/mod.rs")).unwrap(),
        "pub mod button;\n"
    );
    assert_eq!(
        fs::read_to_string(app.join("src/primitives/theme.rs")).unwrap(),
        include_str!("../../registry/src/primitives/theme/theme.rs")
    );
    assert_eq!(
        fs::read_to_string(app.join("src/primitives/mod.rs")).unwrap(),
        "pub mod theme;\npub mod motion;\n"
    );
    fs::write(&button, "// customized").unwrap();
    cli(&app, &["add", "button"], false);
    cli(
        tmp.path(),
        &["new", "my-app", "--template", "counter"],
        false,
    );
    assert_eq!(fs::read_to_string(button).unwrap(), "// customized");
}

#[test]
fn counter_uses_the_starter_and_shared_button() {
    let tmp = tempfile::tempdir().unwrap();
    cli(tmp.path(), &["new", "demo", "--template", "counter"], true);
    let src = tmp.path().join("demo/src");
    assert_eq!(
        fs::read_to_string(src.join("view.rs")).unwrap(),
        gpui_ui_registry::COUNTER
    );
    assert_eq!(
        fs::read_to_string(src.join("components/button.rs")).unwrap(),
        include_str!("../../registry/src/components/button/button.rs")
    );
}

#[test]
fn invalid_input_leaves_no_files() {
    let tmp = tempfile::tempdir().unwrap();
    cli(tmp.path(), &["new", "bad name"], false);
    cli(tmp.path(), &["new", "demo", "--template", "missing"], false);
    cli(tmp.path(), &["add", "button"], false);
    cli(tmp.path(), &["add", "../other"], false);
    assert_eq!(tmp.path().read_dir().unwrap().count(), 0);
}

#[test]
fn existing_flat_module_is_extended_without_shadowing() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    fs::create_dir(&src).unwrap();
    fs::write(
        tmp.path().join("Cargo.toml"),
        "[package]\nname = \"example\"",
    )
    .unwrap();
    fs::write(src.join("main.rs"), "mod components;\nfn main() {}").unwrap();
    fs::write(src.join("components.rs"), "pub mod badge;").unwrap();
    cli(tmp.path(), &["add", "button"], true);
    assert_eq!(
        fs::read_to_string(src.join("components.rs")).unwrap(),
        "pub mod badge;\npub mod button;\n"
    );
    assert_eq!(
        fs::read_to_string(src.join("main.rs")).unwrap(),
        "mod components;\nfn main() {}\npub mod primitives;\n"
    );
    assert!(!src.join("components/mod.rs").exists());
}

#[test]
fn batch_add_installs_shared_dependencies_once_and_updates_manifest() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let src = root.join("src");
    fs::create_dir(&src).unwrap();
    fs::write(src.join("lib.rs"), "// pub mod components;\n").unwrap();
    fs::write(root.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();
    cli(
        root,
        &[
            "add",
            "button",
            "theme-toggle",
            "badge",
            "accordion",
            "button",
        ],
        true,
    );
    assert_eq!(
        fs::read_to_string(src.join("lib.rs")).unwrap(),
        "// pub mod components;\npub mod primitives;\npub mod components;\n"
    );
    assert_eq!(
        fs::read_to_string(src.join("components/mod.rs")).unwrap(),
        "pub mod button;\npub mod switch;\npub mod theme_toggle;\npub mod badge;\npub mod accordion;\n"
    );
    assert_eq!(
        fs::read_to_string(src.join("primitives/mod.rs")).unwrap(),
        "pub mod theme;\npub mod motion;\n"
    );
    assert!(src.join("components/theme_toggle.rs").is_file());
    assert_eq!(
        fs::read_to_string(src.join("components/accordion.rs")).unwrap(),
        include_str!("../../registry/src/components/accordion/accordion.rs")
    );
    let cargo = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("[dependencies]"));
    assert!(cargo.contains("gpui = \"0.3\""));
}

#[test]
fn sequential_installs_reuse_customized_primitives() {
    let tmp = tempfile::tempdir().unwrap();
    cli(tmp.path(), &["new", "demo"], true);
    let app = tmp.path().join("demo");
    cli(&app, &["add", "theme"], true);
    let theme = app.join("src/primitives/theme.rs");
    fs::write(&theme, "// custom theme").unwrap();
    cli(&app, &["add", "theme_toggle"], true);
    cli(&app, &["add", "button"], true);
    assert_eq!(fs::read_to_string(theme).unwrap(), "// custom theme");
    assert_eq!(
        fs::read_to_string(app.join("src/primitives/mod.rs")).unwrap(),
        "pub mod theme;\npub mod motion;\n"
    );
    assert_eq!(
        fs::read_to_string(app.join("Cargo.toml")).unwrap(),
        gpui_ui_registry::MANIFEST.replace("{{name}}", "demo")
    );
}

#[test]
fn invalid_batch_or_inline_module_fails_before_writing_sources() {
    let tmp = tempfile::tempdir().unwrap();
    cli(tmp.path(), &["new", "demo"], true);
    let app = tmp.path().join("demo");
    cli(&app, &["add", "button", "missing"], false);
    fs::write(app.join("src/main.rs"), "mod components {}\nfn main() {}").unwrap();
    cli(&app, &["add", "button"], false);
    assert!(!app.join("src/primitives/theme.rs").exists());
    assert!(!app.join("src/components/button.rs").exists());
}

#[test]
fn calendar_installs_its_rust_dependency() {
    let tmp = tempfile::tempdir().unwrap();
    cli(tmp.path(), &["new", "demo"], true);
    let app = tmp.path().join("demo");
    cli(&app, &["add", "calendar"], true);
    let cargo = fs::read_to_string(app.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("chrono = \"0.4.46\""));
}

#[test]
fn ai_patterns_install_beside_base_components() {
    let tmp = tempfile::tempdir().unwrap();
    cli(tmp.path(), &["new", "conversation"], true);
    let app = tmp.path().join("conversation");
    cli(&app, &["add", "message"], true);
    cli(&app, &["add", "ai_chat", "ai_message"], true);
    let modules = fs::read_to_string(app.join("src/components/mod.rs")).unwrap();
    for name in ["message", "ai_message", "ai_chat", "message_scroller"] {
        assert_eq!(modules.matches(&format!("pub mod {name};")).count(), 1);
        assert!(app.join(format!("src/components/{name}.rs")).exists());
    }
    let list = Command::new(env!("CARGO_BIN_EXE_gpui-ui"))
        .arg("list")
        .output()
        .unwrap();
    assert!(list.status.success());
    let text = String::from_utf8(list.stdout).unwrap();
    assert!(
        text.lines()
            .any(|line| line.starts_with("AI Components:") && line.contains("ai_chat"))
    );
    assert!(
        !text
            .lines()
            .any(|line| line.starts_with("Components:") && line.contains("ai_chat"))
    );
}

#[test]
fn desktop_templates_copy_the_same_blocks_and_only_multi_adds_windows() {
    let tmp = tempfile::tempdir().unwrap();
    for template in ["single-window", "multi-window"] {
        cli(tmp.path(), &["new", template, "--template", template], true);
        let app = tmp.path().join(template);
        let src = app.join("src");
        let main = fs::read_to_string(src.join("main.rs")).unwrap();
        syn::parse_file(&main).unwrap();
        let multi = template == "multi-window";
        assert_eq!(main.contains("windows::project_windows()"), multi);
        assert_eq!(src.join("windows.rs").exists(), multi);
        for name in [
            "block_workspace",
            "block_task_list",
            "block_project_summary",
            "checkbox",
            "button",
        ] {
            let file = fs::read_to_string(src.join(format!("components/{name}.rs"))).unwrap();
            let item = gpui_ui_registry::ITEMS
                .iter()
                .find(|item| item.name == name)
                .unwrap();
            assert_eq!(file, item.source);
        }
        cli(&app, &["add", "switch"], true);
        cli(
            tmp.path(),
            &["new", template, "--template", "counter"],
            false,
        );
        assert_eq!(fs::read_to_string(src.join("main.rs")).unwrap(), main);
    }
}

#[test]
fn picker_retries_invalid_choice_and_cancels_on_eof() {
    use std::{io::Write, process::Stdio};
    for (input, success) in [("studio\ninvalid\n2\n", true), ("incomplete\n", false)] {
        let tmp = tempfile::tempdir().unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_gpui-ui"))
            .current_dir(tmp.path())
            .arg("new")
            .env("NO_COLOR", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.success(), success);
        assert!(!output.stdout.contains(&0x1b));
        if success {
            assert!(tmp.path().join("studio/src/windows.rs").exists());
        } else {
            assert_eq!(tmp.path().read_dir().unwrap().count(), 0);
        }
    }
}

#[test]
fn standalone_terminal_template() {
    let tmp = tempfile::tempdir().unwrap();
    let args = ["new", "console", "--template", "tui"];
    cli(tmp.path(), &args, true);
    let app = tmp.path().join("console");
    let manifest = fs::read_to_string(app.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("ratatui") && manifest.contains("crossterm"));
    assert!(!manifest.contains("gpui"));
    assert!(!app.join("src/view.rs").exists());
    let main = fs::read_to_string(app.join("src/main.rs")).unwrap();
    syn::parse_file(&main).unwrap();
    cli(tmp.path(), &args, false);
    assert_eq!(fs::read_to_string(app.join("src/main.rs")).unwrap(), main);
}
