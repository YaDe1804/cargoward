// Copyright (c) 2026 The cargoward Contributors
// SPDX-License-Identifier: AGPL-3.0-only

//! Smoke tests for the `cargoward-core` public error surface.

#![forbid(unsafe_code)]

use cargoward_core::Error;

#[test]
fn not_implemented_error_names_the_operation() {
    let error = Error::NotImplemented { operation: "scan" };
    assert_eq!(error.to_string(), "scan is not implemented");
}
