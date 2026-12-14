use std::{env, fs, process::Command};

fn main() {
    for name in ["CORONATIO_BUILD_SHA", "CORONATIO_SOURCE_SHA", "CI_COMMIT_SHA"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    println!("cargo:rerun-if-changed=.git/HEAD");
    println!("cargo:rerun-if-changed=.git/packed-refs");
    if let Ok(head) = fs::read_to_string(".git/HEAD") {
        if let Some(reference) = head.trim().strip_prefix("ref: ") {
            println!("cargo:rerun-if-changed=.git/{reference}");
        }
    }

    let sha = ["CORONATIO_BUILD_SHA", "CORONATIO_SOURCE_SHA", "CI_COMMIT_SHA"]
        .iter()
        .find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()))
        .or_else(|| {
            let output = Command::new("git").args(["rev-parse", "HEAD"]).output().ok()?;
            if !output.status.success() {
                return None;
            }
            let sha = String::from_utf8(output.stdout).ok()?;
            let sha = sha.trim();
            (!sha.is_empty()).then(|| sha.to_owned())
        })
        .unwrap_or_else(|| "unknown".to_owned());
    println!("cargo:rustc-env=CORONATIO_LIVENESS_MARKER=coronatio.liveness.v1{sha}");
}
