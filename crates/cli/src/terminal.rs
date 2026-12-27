use crate::Result;
use std::{
    env,
    io::{self, IsTerminal, Write},
    path::Path,
};

const CHOICES: [(&str, &str); 6] = [
    (
        "single-window",
        "Project dashboard with a sidebar and checklist",
    ),
    (
        "multi-window",
        "Dashboard with detachable, synchronized projects",
    ),
    ("tui", "Terminal task board with keyboard navigation"),
    ("minimal", "One window and a blank canvas"),
    ("counter", "Interactive buttons and a click counter"),
    ("dashboard", "Analytics dashboard with bundled fonts"),
];

fn paint(text: &str, color: &str) -> String {
    if interactive() {
        format!("\x1b[{color}m{text}\x1b[0m")
    } else {
        text.to_owned()
    }
}

fn prompt(label: &str) -> Result<String> {
    print!("  {}  {label} ", paint(">", "96"));
    io::stdout().flush()?;
    let mut answer = String::new();
    if io::stdin().read_line(&mut answer)? == 0 {
        return Err("cancelled before creating a project".into());
    }
    Ok(answer.trim().to_owned())
}

fn plain_picker() -> Result<(String, &'static str)> {
    println!("\n  {}   Create an app\n", "GPUI UI");
    let name = prompt("Project name (my-app)")?;
    println!();
    for (i, (template, description)) in CHOICES.iter().enumerate() {
        println!(
            "  {}  {:<16} {}",
            paint(&(i + 1).to_string(), "95"),
            template,
            paint(description, "90")
        );
    }
    println!();
    loop {
        let choice = prompt("Template (1)")?;
        if let Some((template, _)) = CHOICES.iter().enumerate().find_map(|(i, entry)| {
            (choice == entry.0 || choice == (i + 1).to_string() || (choice.is_empty() && i == 0))
                .then_some(entry)
        }) {
            return Ok((
                if name.is_empty() {
                    "my-app".into()
                } else {
                    name
                },
                template,
            ));
        }
        println!("     Choose a number from 1 to 6 or enter a template name.");
    }
}

use std::{sync::mpsc, thread, time::Duration};

pub struct Setup {
    pub directory: String,
    pub template: &'static str,
    pub features: Vec<&'static str>,
}

pub fn header() {
    if interactive() {
        println!("\n{}\n", paint(" GPUI UI ", "46;30"));
    }
}

fn wizard() -> io::Result<Setup> {
    cliclack::intro(paint(" Create GPUI app ", "46;30"))?;
    let directory: String = cliclack::input("Project name")
        .placeholder("my-app")
        .default_input("my-app")
        .validate(|name: &String| {
            let path = Path::new(name);
            if path.exists() {
                Err("This path already exists. Choose a new directory.")
            } else if crate::package_name(path).is_err() {
                Err("Choose a valid package name starting with a letter.")
            } else if path
                .parent()
                .is_some_and(|p| !p.as_os_str().is_empty() && !p.is_dir())
            {
                Err("The parent directory does not exist.")
            } else {
                Ok(())
            }
        })
        .interact()?;
    let mut picker = cliclack::select("Template");
    for (id, hint) in CHOICES {
        picker = picker.item(id, id, hint);
    }
    let template = picker.interact()?;
    let features = if matches!(template, "minimal" | "tui") {
        Vec::new()
    } else {
        cliclack::multiselect("Features to add (Space to select, Enter to continue)")
            .required(false)
            .item("--workspace", "Cargo workspace", "Put the app in app/")
            .item("--pointer", "Pointer cursor", "Use a pointer for buttons")
            .item("--rtl", "Right-to-left layout", "Start with RTL controls")
            .interact()?
    };
    Ok(Setup {
        directory,
        template,
        features,
    })
}

pub fn choose() -> Result<Option<Setup>> {
    if !interactive() || !io::stdin().is_terminal() || !io::stderr().is_terminal() {
        let (directory, template) = plain_picker()?;
        return Ok(Some(Setup {
            directory,
            template,
            features: Vec::new(),
        }));
    }
    match wizard() {
        Ok(setup) => Ok(Some(setup)),
        Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub fn created(root: &Path, name: &str, template: &str) {
    let path = root.display().to_string();
    let dir = if path == name {
        path
    } else {
        format!("{path:?}")
    };
    let summary = format!("Created {name} ({template})");
    let steps = format!("cd {dir}\ncargo run");
    if interactive() && io::stderr().is_terminal() {
        let _ = cliclack::log::success(&summary);
        let _ = cliclack::note("Next steps", &steps);
        let _ = cliclack::outro("Done");
    } else {
        println!("{summary}\n{steps}");
    }
}

const FRAME: Duration = Duration::from_millis(60);
const RAMP: &[u8] = b" .:-=+*#%@";
fn motion_enabled() -> bool {
    env::var_os("GPUI_UI_REDUCED_MOTION").is_none()
}

fn loading_wave(frame: usize) -> String {
    (0usize..12)
        .map(|column| {
            let distance = column.abs_diff(frame % 20);
            let weight = 9usize.saturating_sub(distance.min(20 - distance) * 2);
            RAMP[weight] as char
        })
        .collect()
}

fn interactive() -> bool {
    io::stdout().is_terminal()
        && env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
        && env::var("TERM").as_deref() != Ok("dumb")
}

/// Animate only while real filesystem work is outstanding. Dropping the
/// sender also clears the status line on early returns and errors.
pub struct Progress {
    sender: Option<mpsc::Sender<&'static str>>,
    renderer: Option<thread::JoinHandle<()>>,
}

impl Progress {
    pub fn start(mut label: &'static str) -> Self {
        if !interactive() || !io::stderr().is_terminal() || !motion_enabled() {
            return Self {
                sender: None,
                renderer: None,
            };
        }
        let (sender, events) = mpsc::channel();
        let renderer = thread::spawn(move || {
            for tick in 0.. {
                let wave = loading_wave(tick);
                let cols = crossterm::terminal::size().unwrap_or((80, 24)).0 as usize;
                let available = cols.saturating_sub(wave.len() + 5);
                let stage: String = label.chars().take(available).collect();
                if available > 0 {
                    eprint!("\r\x1b[2K  \x1b[96m{wave}\x1b[0m  {stage}");
                }
                match events.recv_timeout(FRAME) {
                    Ok(next) => label = next,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
            eprint!("\r\x1b[2K");
        });
        Self {
            sender: Some(sender),
            renderer: Some(renderer),
        }
    }
    pub fn stage(&mut self, label: &'static str) {
        if let Some(sender) = &self.sender {
            let _ = sender.send(label);
        }
    }
}
impl Drop for Progress {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(renderer) = self.renderer.take() {
            let _ = renderer.join();
        }
    }
}

pub fn group(label: &str, names: &[&str]) {
    if !interactive() {
        println!("{label}: {}", names.join(", "));
        return;
    }
    println!(
        "  {}  {}",
        paint(label, "1;96"),
        paint(&names.len().to_string(), "90")
    );
    let width = names.iter().map(|s| s.len()).max().unwrap_or(0) + 3;
    let columns =
        usize::from(crossterm::terminal::size().unwrap_or((80, 24)).0).saturating_sub(4) / width;
    for row in names.chunks(columns.max(1)) {
        print!("    ");
        for name in row {
            print!("{name:width$}");
        }
        println!();
    }
    println!();
}

pub fn success(message: impl std::fmt::Display) {
    if interactive() {
        print!("  {}  ", paint("✓", "92"));
    }
    println!("{message}");
}

#[cfg(test)]
mod animation_tests {
    use super::*;
    #[test]
    fn wave_loops_without_changing_width() {
        for tick in 0..20 {
            assert_eq!(loading_wave(tick).len(), 12);
            assert_eq!(loading_wave(tick), loading_wave(tick + 20));
            assert_ne!(loading_wave(tick), loading_wave(tick + 1));
        }
    }
}
