fn main() -> std::process::ExitCode {
    gpui_ui::cli(std::env::args().skip(1))
}
