// Copyright (c) 2026 Grapple Systems LLC, All rights reserved.
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg_attr(not(any(feature = "std", feature = "wasm", feature = "node")), no_std)]

//! A library for interfacing with Grapple Probes.
//!
//! ```no_run
//! # fn main() -> Result<(), grapple_probe::Error> {
//! // Print out the serial number, measured target voltage, and commanded signal voltage for each detected Grapple Probe.
//! for probe in grapple_probe::GrappleProbe::all_blocking()? {
//!     println!("grapple probe: {}", probe.get_serial_number().unwrap());
//!
//!     let mut dap = probe.open_cmsis_dap_blocking().unwrap();
//!     let status = dap.get_status_blocking().unwrap();
//!     println!("\ttvcc: {} mv, signal: {} mv", status.target_mv, status.signal_mv);
//! }
//!
//! Ok(())
//! # }
//! ```

/// Protocol packet definitions.
pub mod proto;

/// Configuration field definitions.
pub mod field;

/// Host-side USB communication (requires `std`, `wasm`, or `node` feature).
#[cfg(any(feature = "std", feature = "wasm", feature = "node"))]
mod host;

#[cfg(any(feature = "std", feature = "wasm", feature = "node"))]
pub use host::{Error, GrappleProbe, GrappleProbeSession, PowerControl, Status};

/// JavaScript bindings for WASM and Node.js
#[cfg(any(feature = "wasm", feature = "node"))]
mod js;

#[cfg(any(feature = "wasm", feature = "node"))]
pub use js::*;
