// Copyright (c) 2026 DraftCraft Engineering Ventures {D.E.V.} and contributors.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The ACIS exporter: writes the open design's exact solids as an ACIS file, SAT text (`sat`
//! entry, save format 400) or SAB binary (`sab` entry, save format 700), one ACIS body per solid.
//!
//! The design is read through read-only commands every SolidCraft has, which the manifest lists;
//! `rebuild` turns their replies into exact solids, and `acis` (shared with the importer) writes
//! them.

// Never crash on a hostile file: no panicking calls outside tests.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable))]

#[cfg(target_arch = "wasm32")]
mod guest {
    wit_bindgen::generate!({ path: "wit", world: "exporter-plugin" });

    use craft::plugin::commands;
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::formats_provider::Guest;

    struct Exporter;

    impl Guest for Exporter {
        fn export_file(slot: String, _options: String) -> Result<Vec<u8>, PluginError> {
            crate::export(
                |command, args| {
                    let reply = commands::run(command, &args.to_string()).map_err(|e| format!("{command}: {e:?}"))?;
                    serde_json::from_str(&reply).map_err(|e| format!("{command} gave an unreadable reply: {e}"))
                },
                slot == "sab",
            )
            .map_err(|e| PluginError::InvalidInput(FieldFailure { field: "design".into(), reason: e }))
        }
    }

    export!(Exporter);
}

// Shared with the importer, whose half (the reader) only the tests use here.
#[path = "../shared/acis/mod.rs"]
#[allow(dead_code, unused_imports, clippy::type_complexity)]
pub(crate) mod acis;
pub mod rebuild;

use serde_json::Value;

/// The open design as an ACIS file, SAB when `binary`, else SAT, read through `run`, which runs
/// a read-only command with JSON arguments and returns its reply.
pub fn export(run: impl FnMut(&str, Value) -> Result<Value, String>, binary: bool) -> Result<Vec<u8>, String> {
    let step = rebuild::design_step(run)?;
    acis::from_step(&step, binary).map_err(|e| e.0)
}

#[cfg(test)]
mod tests;
