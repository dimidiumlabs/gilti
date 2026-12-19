// SPDX-FileCopyrightText: 2026 Nikolay Govorov
// SPDX-License-Identifier: BSD-3-Clause

fn main() {
    gilti_ui_build::build(
        "APPLICATION",
        &["src/styles", "src/components", "src/endpoints"],
        &["src/assets"],
    )
    .expect("failed to compile UI assets");
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR is set by the build system");
    let output = format!("{out_dir}/licenses.json");
    if let Some(report) = std::env::var_os("GILTI_LICENSES_JSON") {
        std::fs::copy(report, output).expect("failed to copy licenses.json");
        return;
    }

    println!("cargo::rerun-if-changed=../../Cargo.lock");
    println!("cargo::rerun-if-changed=../../tasks/licenses-json.py");
    println!("cargo::rerun-if-changed=../../mise.toml");
    println!("cargo::rerun-if-changed=../../mise.lock");

    let target = std::env::var("TARGET").expect("TARGET is set by Cargo");
    let status = std::process::Command::new("mise")
        .env("MISE_DISABLE_TOOLS", "helm,shellcheck,python")
        .env("MISE_NO_UPDATE_NOTIFIER", "1")
        .args([
            "run",
            "licenses-json",
            "--",
            "--manifest-path",
            "Cargo.toml",
            "--output",
            &output,
            "--target",
            &target,
        ])
        .status()
        .expect("failed to run licenses-json task");
    assert!(status.success(), "failed to generate licenses.json");
}
