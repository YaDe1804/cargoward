// Copyright (c) 2026 The cargoward Contributors
// SPDX-License-Identifier: AGPL-3.0-only

//! Domain model and analysis for the cargoward supply-chain firewall.
//!
//! This crate does not read the filesystem, the network, or a terminal, and it
//! does not depend on the CLI. Callers pass already loaded input. See
//! ADR-0002 and ADR-0006.

#![forbid(unsafe_code)]

mod error;

pub use error::Error;
pub use error::Result;
