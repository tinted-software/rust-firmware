use std::ffi::OsString;
use std::process::Command;

use winnow_args::{Args, Subcommand};

#[derive(Args, Debug)]
struct Cli {
    #[arg(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Build the firmware image for the target architecture.
    Build(BuildArgs),
    /// Forward any other subcommand directly to cargo.
    #[arg(external)]
    Cargo(Vec<OsString>),
}

#[derive(Args, Debug, Default)]
struct BuildArgs {
    /// Target architecture (aarch64/arm64 or x86_64/x86).
    #[arg(long, default = "aarch64")]
    arch: String,
    /// Build in release mode.
    #[arg(long)]
    release: bool,
}

fn main() {
    let cli = Cli::parse();
    let status = match cli.cmd.unwrap_or_else(|| {
        Cmd::Build(BuildArgs {
            arch: "aarch64".to_string(),
            release: false,
        })
    }) {
        Cmd::Build(args) => {
            let (target, pkg) = match args.arch.as_str() {
                "aarch64" | "arm64" => ("aarch64-unknown-none", "tinted-uefi-firmware"),
                "x86_64" | "x86" => ("x86_64-unknown-uefi", "tinted-uefi-firmware"),
                other => {
                    eprintln!("unsupported arch: {other}");
                    std::process::exit(2);
                }
            };
            let mut cmd = Command::new("cargo");
            cmd.args(["build", "-p", pkg, "--target", target]);
            if args.release {
                cmd.arg("--release");
            }
            cmd.args(["-Zbuild-std=core,alloc"])
                .env("RUSTC_BOOTSTRAP", "1")
                .status()
                .expect("failed to run cargo")
        }
        Cmd::Cargo(args) => Command::new("cargo")
            .args(&args)
            .status()
            .expect("failed to run cargo"),
    };
    std::process::exit(status.code().unwrap_or(1));
}
