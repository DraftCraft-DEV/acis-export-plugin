// Copyright (c) 2026 DraftCraft Engineering Ventures {D.E.V.} and contributors.
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde_json::{Value, json};

use super::*;

/// What SolidCraft 0.54 answered about a test design (`scripts/fixtures.py`).
fn fixture(case: &str) -> Value {
    let path = format!("{}/tests-data/{case}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(&path).expect("fixture")).expect("fixture JSON")
}

/// `run` answering from a fixture, as SolidCraft would.
fn host(data: &Value) -> impl FnMut(&str, Value) -> Result<Value, String> + '_ {
    move |command: &str, args: Value| {
        if command == "document.inspect" {
            return Ok(data["document.inspect"].clone());
        }
        let body = args.get("body").or_else(|| args.get("bodies").and_then(|b| b.get(0))).and_then(Value::as_str).ok_or("no body")?;
        data["bodies"][body].get(command).cloned().ok_or_else(|| format!("{command} was not asked for {body}"))
    }
}

/// The measured volumes of a fixture's bodies.
fn volumes(data: &Value) -> Vec<f64> {
    data["document.inspect"]["bodies"]
        .as_array()
        .expect("bodies")
        .iter()
        .map(|b| data["bodies"][b["name"].as_str().expect("name")]["inspect.measure"]["bodies"][0]["volume_mm3"].as_f64().expect("volume"))
        .collect()
}

/// Each case's bodies rebuild as solids of SolidCraft's volume (checked inside), and write as SAT
/// and SAB that read back with the same volumes.
#[test]
fn every_test_design_rebuilds_and_round_trips_through_acis() {
    for case in ["plate", "fillets", "slanted-hole", "pipe", "primitives"] {
        let data = fixture(case);
        let want = volumes(&data);
        for binary in [false, true] {
            let bytes = export(host(&data), binary).unwrap_or_else(|e| panic!("{case}: {e}"));
            let back = acis::to_step(&bytes, case).unwrap_or_else(|e| panic!("{case}: read back: {e}"));
            assert_eq!(back.solids, want.len(), "{case}");
            let (solids, failures) = acis::step_solids(&back.step).expect("STEP");
            assert!(failures.is_empty(), "{case}: {failures:?}");
            for (solid, want) in solids.iter().zip(&want) {
                let got = solid.volume(1e-7).expect("volume");
                assert!((got - want).abs() <= 1e-6 * want, "{case}: {got} != {want}");
            }
        }
    }
}

#[test]
fn a_spline_face_refuses_the_body_with_its_name() {
    let mut data = fixture("pipe");
    data["bodies"]["Body1"]["model.faces"]["faces"][0]["surface_type"] = json!("spline");
    let err = export(host(&data), false).unwrap_err();
    assert!(err.contains("Body1") && err.contains("spline"), "{err}");
}

#[test]
fn hostile_replies_are_refused_not_panicked_on() {
    let data = fixture("fillets");
    let bad = [
        json!({}),
        json!({"bodies": []}),
        json!({"bodies": [{"name": "Body1"}], "faces": "x"}),
        json!({"faces": [{"name": "F", "surface_type": "plane", "point": [0, 0], "plane_normal": [0, 0, 1]}]}),
        json!({"faces": [{"name": "F", "surface_type": "cylinder", "point": [0, 0, 0], "cylinder": {"origin": [0, 0, 0], "axis": [0, 0, 0], "radius": -1}}]}),
    ];
    for reply in &bad {
        for command in ["document.inspect", "model.faces", "model.edges", "inspect.measure"] {
            // A document.inspect reply that names the body is a good one.
            if command == "document.inspect" && reply.get("bodies").and_then(|b| b.get(0)).is_some() {
                continue;
            }
            let mut d = data.clone();
            if command == "document.inspect" {
                d[command] = reply.clone();
            } else {
                d["bodies"]["Body1"][command] = reply.clone();
            }
            assert!(export(host(&d), false).is_err(), "{command}: {reply}");
        }
    }
    assert!(export(|_, _| Err("unknown command".to_string()), false).is_err());
    // Edges whose ends are moved off their faces are no curve the exporter can trust.
    let mut d = data.clone();
    if let Some(edges) = d["bodies"]["Body1"]["model.edges"]["edges"].as_array_mut() {
        for e in edges {
            e["end"][2] = json!(e["end"][2].as_f64().unwrap_or(0.0) + 0.5);
        }
    }
    assert!(export(host(&d), false).is_err());
}

/// Writes each case's rebuilt STEP, before it is read back, to `target/rebuilt-<case>.step`:
/// `cargo test -- --ignored dump_rebuilt_step`; also writes each case as `target/<case>.sat` and `.sab`.
#[test]
#[ignore = "writes files for debugging"]
fn dump_rebuilt_step() {
    for case in ["plate", "fillets", "slanted-hole", "pipe", "primitives"] {
        let data = fixture(case);
        match rebuild::rebuilt_step(host(&data)) {
            Ok((text, _)) => std::fs::write(format!("{}/target/rebuilt-{case}.step", env!("CARGO_MANIFEST_DIR")), text).expect("write"),
            Err(e) => eprintln!("{case}: {e}"),
        }
        for (binary, ext) in [(false, "sat"), (true, "sab")] {
            match export(host(&data), binary) {
                Ok(bytes) => std::fs::write(format!("{}/target/{case}.{ext}", env!("CARGO_MANIFEST_DIR")), bytes).expect("write"),
                Err(e) => eprintln!("{case}.{ext}: {e}"),
            }
        }
    }
}
