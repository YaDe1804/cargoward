// Copyright (c) 2026 The cargoward Contributors
// SPDX-License-Identifier: AGPL-3.0-only

/// Failure returned by the core library.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The named operation is part of the crate surface and has no body yet.
    #[error("{operation} is not implemented")]
    NotImplemented {
        /// Short operation name, for example `scan`.
        operation: &'static str,
    },
}

/// Result returned by the core library.
pub type Result<T> = std::result::Result<T, Error>;
