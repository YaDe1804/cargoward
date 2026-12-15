// Copyright (c) 2026 The cargoward Contributors
// SPDX-License-Identifier: AGPL-3.0-only

//! Integration tests for the `cargo-ward` command-line interface.

#![forbid(unsafe_code)]

use assert_cmd::Command;

#[test]
fn cargo_ward_version_prints_the_package_version() {
    let mut command = Command::cargo_bin("cargo-ward").expect("build cargo-ward");
    command
        .args(["ward", "version"])
        .assert()
        .success()
        .stdout(predicates::str::contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn cargo_ward_scan_is_not_implemented() {
    let mut command = Command::cargo_bin("cargo-ward").expect("build cargo-ward");
    command
        .args(["ward", "scan"])
        .assert()
        .code(2)
        .stderr(predicates::str::contains("not implemented"));
}
