//! The program `vyrds-server`: `serve` runs the game server from a settings
//! file, and `dev-cert` writes a self-signed certificate for local play.

use std::ffi::OsString;
use std::path::PathBuf;

use anyhow::{Context, anyhow, bail};
use tracing_subscriber::EnvFilter;
use vyrds_server::{Settings, dev_cert};

const USAGE: &str = "\
vyrds-server: the Vyrds game server

Usage:
  vyrds-server serve --config <path>
      Serves games over TLS with the settings of a TOML file. See
      vyrds-server.example.toml for the keys. Stops cleanly on Ctrl-C or
      a termination signal. Set RUST_LOG to choose what is logged
      (default: info).

  vyrds-server dev-cert --out <folder> [--name <name>]...
      Writes cert.pem and key.pem, a self-signed certificate for local
      play: valid for localhost, 127.0.0.1, ::1, 10.0.2.2 and every
      name given.

  vyrds-server --help
      Shows this text.
";

/// What the command line asks for.
enum Command {
    Help,
    Serve { config: PathBuf },
    DevCert { out: PathBuf, names: Vec<String> },
}

fn main() -> anyhow::Result<()> {
    match parse(std::env::args_os().skip(1))? {
        Command::Help => {
            print!("{USAGE}");
            Ok(())
        }
        Command::Serve { config } => serve(&config),
        Command::DevCert { out, names } => {
            let files = dev_cert::write(&out, &names)?;
            println!("certificate: {}", files.certificate.display());
            println!("private key: {}", files.private_key.display());
            Ok(())
        }
    }
}

#[tokio::main]
async fn serve(config: &std::path::Path) -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_writer(std::io::stderr)
        .init();
    let settings = Settings::load(config)?;
    let running = vyrds_server::start(settings, None).await?;
    println!("listening on https://{}", running.address());
    running.run_until(stop_signal()).await?;
    Ok(())
}

/// Completes on Ctrl-C and, on Unix, on a termination signal.
async fn stop_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        match signal(SignalKind::terminate()) {
            Ok(mut terminate) => {
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {}
                    _ = terminate.recv() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

/// Reads the arguments after the program name. A repeated `--config` or
/// `--out` keeps its last value; every `--name` is kept.
fn parse(args: impl IntoIterator<Item = OsString>) -> anyhow::Result<Command> {
    let mut args = args.into_iter();
    let Some(command) = args.next() else {
        bail!("a command is needed: serve or dev-cert; try --help");
    };
    match command.to_str() {
        Some("--help") => Ok(Command::Help),
        Some("serve") => {
            let mut config = None;
            while let Some(arg) = args.next() {
                match arg.to_str() {
                    Some("--help") => return Ok(Command::Help),
                    Some("--config") => config = Some(PathBuf::from(value("--config", &mut args)?)),
                    _ => return Err(unknown_option(&arg)),
                }
            }
            let config = config.context("serve needs --config <path>")?;
            Ok(Command::Serve { config })
        }
        Some("dev-cert") => {
            let mut out = None;
            let mut names = Vec::new();
            while let Some(arg) = args.next() {
                match arg.to_str() {
                    Some("--help") => return Ok(Command::Help),
                    Some("--out") => out = Some(PathBuf::from(value("--out", &mut args)?)),
                    Some("--name") => {
                        let name = value("--name", &mut args)?;
                        let name = name
                            .into_string()
                            .map_err(|_| anyhow!("--name needs a name in plain text"))?;
                        names.push(name);
                    }
                    _ => return Err(unknown_option(&arg)),
                }
            }
            let out = out.context("dev-cert needs --out <folder>")?;
            Ok(Command::DevCert { out, names })
        }
        _ => bail!("{} is not a command; try --help", command.to_string_lossy()),
    }
}

fn value(option: &str, args: &mut impl Iterator<Item = OsString>) -> anyhow::Result<OsString> {
    args.next()
        .with_context(|| format!("{option} needs a value after it"))
}

fn unknown_option(arg: &OsString) -> anyhow::Error {
    anyhow!("{} is not an option; try --help", arg.to_string_lossy())
}
