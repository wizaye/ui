fn main() -> std::process::ExitCode {
    let mut args = std::env::args().skip(1).peekable();
    // Cargo repeats the subcommand name as the first argument.
    if args.peek().is_some_and(|arg| arg == "gpui-ui") {
        args.next();
    }
    gpui_ui::cli(args)
}
