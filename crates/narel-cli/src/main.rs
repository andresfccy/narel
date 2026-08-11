use std::{env, process::ExitCode};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    run(env::args().skip(1))
}

fn run(mut args: impl Iterator<Item = String>) -> ExitCode {
    match (args.next().as_deref(), args.next()) {
        (Some("--version" | "-V"), None) => {
            println!("narel {VERSION}");
            ExitCode::SUCCESS
        }
        (Some("--help" | "-h") | None, None) => {
            println!(
                "Narel semantic frontend compiler (experimental)\n\nUsage: narel <COMMAND>\n\nCommands:\n  verify   Planned for Cycle 1\n  build    Planned for Cycle 2\n  inspect  Planned for Cycle 1\n\nOptions:\n  -h, --help     Print help\n  -V, --version  Print version"
            );
            ExitCode::SUCCESS
        }
        (Some("verify" | "build" | "inspect"), _) => {
            eprintln!("this command is documented but not implemented in Cycle 0");
            ExitCode::from(2)
        }
        _ => {
            eprintln!("unknown command; run `narel --help`");
            ExitCode::from(2)
        }
    }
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
