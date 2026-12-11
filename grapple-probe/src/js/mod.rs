// Copyright (c) 2026 Grapple Systems LLC, All rights reserved.
// SPDX-License-Identifier: MIT OR Apache-2.0

// JavaScript bindings for WASM and Node.js

pub(crate) mod shared;

#[cfg(feature = "wasm")]
mod wasm_bindings;

#[cfg(feature = "wasm")]
pub use wasm_bindings::*;

#[cfg(feature = "node")]
mod node_bindings;

#[cfg(feature = "node")]
pub use node_bindings::*;

#[cfg(all(feature = "wasm", feature = "node"))]
compile_error!("features `wasm` and `node` are mutually exclusive");
