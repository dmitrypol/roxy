use std::{fs, io, process::Command};

fn main() -> io::Result<()> {
    run(&["test", "--all-targets"], "tests failed")?;
    run(
        &[
            "llvm-cov",
            "--all-targets",
            "--html",
            "--ignore-filename-regex",
            r"src/bin/roxy-build\.rs",
        ],
        "coverage generation failed",
    )?;
    run(&["build", "--release", "--bins"], "release build failed")?;
    for binary in ["roxy-server", "roxy-cli"] {
        fs::copy(format!("target/release/{binary}"), binary)?;
    }
    println!("compiled roxy-server and roxy-cli and copied to root");
    Ok(())
}

fn run(args: &[&str], failure: &str) -> io::Result<()> {
    if Command::new("cargo").args(args).status()?.success() {
        Ok(())
    } else {
        Err(io::Error::other(failure))
    }
}
