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

    let explicit = |name| env::var(name).ok().filter(|value| !value.is_empty());
    let source = explicit("CORONATIO_SOURCE_SHA");
    let build = explicit("CORONATIO_BUILD_SHA");
    let ci = explicit("CI_COMMIT_SHA");
    let git = if source.is_none() || build.is_none() {
        git_head_sha()
    } else {
        None
    };

    for (name, value) in [("CORONATIO_SOURCE_SHA", &source), ("CORONATIO_BUILD_SHA", &build)] {
        if let Some(sha) = value.as_deref().or(git.as_deref()) {
            println!("cargo:rustc-env={name}={sha}");
        }
    }
    let marker_sha = build.or(source).or(ci).or(git);
    let sha = marker_sha.as_deref().unwrap_or("unknown");
    println!("cargo:rustc-env=CORONATIO_LIVENESS_MARKER=coronatio.liveness.v1{sha}");
}

fn git_head_sha() -> Option<String> {
    let output = Command::new("git").args(["rev-parse", "HEAD"]).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let sha = String::from_utf8(output.stdout).ok()?;
    let sha = sha.trim();
    (sha.len() == 40 && sha.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')))
        .then(|| sha.to_owned())
}
