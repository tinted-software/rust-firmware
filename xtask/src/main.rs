use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "build" {
        let arch = args
            .iter()
            .position(|a| a == "--arch")
            .and_then(|i| args.get(i + 1))
            .cloned()
            .unwrap_or_else(|| "aarch64".to_string());
        let (target, pkg) = match arch.as_str() {
            "aarch64" | "arm64" => ("aarch64-unknown-none", "tinted-uefi-firmware"),
            "x86_64" | "x86" => ("x86_64-unknown-uefi", "tinted-uefi-firmware"),
            _ => {
                eprintln!("unsupported arch: {arch}");
                std::process::exit(2);
            }
        };
        let status = Command::new("cargo")
            .args([
                "build",
                "-p",
                pkg,
                "--target",
                target,
                "-Zbuild-std=core,alloc",
            ])
            .env("RUSTC_BOOTSTRAP", "1")
            .status()
            .expect("failed to run cargo");
        std::process::exit(status.code().unwrap_or(1));
    }
    let status = Command::new("cargo")
        .args(&args)
        .status()
        .expect("failed to run cargo");
    std::process::exit(status.code().unwrap_or(1));
}
