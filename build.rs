use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    let git_commit = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .and_then(|output| {
            if output.status.success() {
                String::from_utf8(output.stdout).ok()
            } else {
                None
            }
        })
        .map(|commit| commit.trim().to_owned())
        .filter(|commit| !commit.is_empty())
        .unwrap_or_else(|| "unknown".to_owned());
    println!("cargo:rustc-env=ROXY_GIT_COMMIT={git_commit}");
    println!("cargo:rerun-if-changed=.git/HEAD");

    let directory = Path::new("src/commands");
    println!("cargo:rerun-if-changed={}", directory.display());
    let mut modules = Vec::new();
    discover(directory, "", &mut modules);
    modules.sort_by(|left, right| left.0.cmp(&right.0));
    let declarations = modules
        .iter()
        .map(|(module, path)| format!("#[path = {path:?}]\nmod {module};"))
        .collect::<Vec<_>>()
        .join("\n");
    let registrations = modules
        .iter()
        .map(|(module, _)| format!("    &{module}::COMMAND,"))
        .collect::<Vec<_>>()
        .join("\n");
    let output = Path::new(&env::var("OUT_DIR").unwrap()).join("command_registry.rs");
    fs::write(output, format!("{declarations}\n\npub(crate) static COMMANDS: &[&dyn Command] = &[\n{registrations}\n];\n")).unwrap();
}

fn discover(directory: &Path, prefix: &str, modules: &mut Vec<(String, PathBuf)>) {
    for entry in fs::read_dir(directory).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().unwrap().to_str().unwrap();
            let next = if prefix.is_empty() {
                name.to_owned()
            } else {
                format!("{prefix}_{name}")
            };
            discover(&path, &next, modules);
        } else if path.extension().is_some_and(|extension| extension == "rs")
            && path.file_stem().is_some_and(|stem| stem != "mod")
        {
            let stem = path.file_stem().unwrap().to_str().unwrap();
            let module = if prefix.is_empty() {
                stem.to_owned()
            } else {
                format!("{prefix}_{stem}")
            };
            modules.push((module, path.canonicalize().unwrap()));
        }
    }
}
