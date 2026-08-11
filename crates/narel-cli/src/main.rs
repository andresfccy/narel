use std::{env, fs, process::ExitCode};

use narel_core::{Diagnostic, Severity, analyze, inspect};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    run(env::args().skip(1))
}

fn run(mut args: impl Iterator<Item = String>) -> ExitCode {
    match (args.next().as_deref(), args.next(), args.next()) {
        (Some("--version" | "-V"), None, None) => {
            println!("narel {VERSION}");
            ExitCode::SUCCESS
        }
        (Some("--help" | "-h") | None, None, None) => {
            print_help();
            ExitCode::SUCCESS
        }
        (Some("inspect"), Some(path), None) => inspect_file(&path),
        (Some("verify" | "build"), _, _) => {
            eprintln!("this command is documented but not implemented in Cycle 1");
            ExitCode::from(2)
        }
        (Some("inspect"), None, None) => {
            eprintln!("usage: narel inspect <file>");
            ExitCode::from(2)
        }
        _ => {
            eprintln!("unknown command or arguments; run `narel --help`");
            ExitCode::from(2)
        }
    }
}

fn inspect_file(path: &str) -> ExitCode {
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("error: could not read `{path}`: {error}");
            return ExitCode::from(2);
        }
    };
    match analyze(&source) {
        Ok(document) => {
            print!("{}", inspect(&document));
            ExitCode::SUCCESS
        }
        Err(diagnostics) => {
            for diagnostic in diagnostics {
                render_diagnostic(path, &diagnostic);
            }
            ExitCode::from(1)
        }
    }
}

fn render_diagnostic(path: &str, diagnostic: &Diagnostic) {
    let severity = match diagnostic.severity {
        Severity::Error => "error",
    };
    eprintln!("{severity}[{}]: {}", diagnostic.code, diagnostic.message);
    if let Some(span) = diagnostic.span {
        eprintln!("  --> {path}:{}:{}", span.start.line, span.start.column);
    }
    if let Some(help) = &diagnostic.help {
        eprintln!("  help: {help}");
    }
}

fn print_help() {
    println!(
        "Narel semantic frontend compiler (experimental)\n\nUsage: narel <COMMAND>\n\nCommands:\n  inspect <file>  Print normalized semantic JSON\n  verify          Planned for a later Cycle 1 slice\n  build           Planned for Cycle 2\n\nOptions:\n  -h, --help     Print help\n  -V, --version  Print version"
    );
}

#[cfg(test)]
mod tests {
    use super::run;
    use std::process::ExitCode;

    #[test]
    fn version_succeeds() {
        assert_eq!(run(["--version".into()].into_iter()), ExitCode::SUCCESS);
    }

    #[test]
    fn placeholders_refuse_to_fake_success() {
        assert_ne!(
            run(["verify".into(), "app.json".into()].into_iter()),
            ExitCode::SUCCESS
        );
    }
}
