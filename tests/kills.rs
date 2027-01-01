//! Pre-registered kills. Fixture bytes live under `fixtures/`.

use origami_deviation_cert::{issue, parse_blueprint, require_canonical, verify};
use std::fs;
use std::path::PathBuf;

fn fixture(name: &str) -> Vec<u8> {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("fixtures");
    path.push(name);
    fs::read(path).unwrap_or_else(|e| panic!("fixture {name}: {e}"))
}

#[test]
fn k1_float_refused_at_exact_field() {
    let err = parse_blueprint(&fixture("float-row.json")).unwrap_err();
    assert_eq!(err.field, "vstrands[0].row");
    assert!(err.reason.contains("float"), "{}", err.reason);
}

#[test]
fn k1_missing_vstrands_refused_at_field() {
    let err = parse_blueprint(&fixture("missing-vstrands.json")).unwrap_err();
    assert_eq!(err.field, "vstrands");
}

#[test]
fn k1_noncanonical_refused() {
    let err = require_canonical(&fixture("square-two-helix.pretty.json")).unwrap_err();
    assert!(
        err.reason.contains("non-canonical"),
        "{} {}",
        err.field,
        err.reason
    );
    require_canonical(&fixture("square-two-helix.canonical.json")).unwrap();
}

#[test]
fn k2_curved_refused_by_coverage() {
    let err = issue(&fixture("curved.canonical.json"), None).unwrap_err();
    assert_eq!(err.field, "path");
    assert!(err.reason.contains("coverage"), "{}", err.reason);
}

#[test]
fn k2_wireframe_refused_by_coverage() {
    let err = issue(&fixture("wireframe-jump.canonical.json"), None).unwrap_err();
    assert!(
        err.reason.contains("coverage") || err.reason.contains("wireframe"),
        "{} {}",
        err.field,
        err.reason
    );
}

#[test]
fn k2_indel_refused_by_coverage() {
    let err = issue(&fixture("indel.canonical.json"), None).unwrap_err();
    assert!(err.field.contains("loop"), "{}", err.field);
}

#[test]
fn k3_planted_shift_fails_and_ideal_claim_passes() {
    let bp = fixture("square-two-helix.canonical.json");
    let ideal = issue(&bp, Some(&fixture("claim-square-ideal.json"))).unwrap();
    assert_eq!(ideal.verdict, "Pass");
    verify(&bp, Some(&fixture("claim-square-ideal.json")), &ideal.bytes).unwrap();

    let shifted = issue(&bp, Some(&fixture("claim-square-shift.json"))).unwrap();
    assert_eq!(shifted.verdict, "Fail");
    verify(
        &bp,
        Some(&fixture("claim-square-shift.json")),
        &shifted.bytes,
    )
    .unwrap();
}

#[test]
fn k4_two_issues_are_byte_identical() {
    let bp = fixture("square-two-helix.canonical.json");
    let claim = fixture("claim-square-ideal.json");
    let a = issue(&bp, Some(&claim)).unwrap();
    let b = issue(&bp, Some(&claim)).unwrap();
    assert_eq!(a.bytes, b.bytes);
}

#[test]
fn k5_forged_stored_verdict_rejected() {
    let bp = fixture("square-two-helix.canonical.json");
    let claim = fixture("claim-square-shift.json");
    let failed = issue(&bp, Some(&claim)).unwrap();
    assert_eq!(failed.verdict, "Fail");
    let forged = String::from_utf8(failed.bytes.clone())
        .unwrap()
        .replace("\"verdict\":\"Fail\"", "\"verdict\":\"Pass\"");
    let err = verify(&bp, Some(&claim), forged.as_bytes()).unwrap_err();
    assert_eq!(err.field, "certificate");
}

#[test]
fn honeycomb_and_subsets_issue() {
    let honey = issue(&fixture("honeycomb-two-helix.canonical.json"), None).unwrap();
    assert_eq!(honey.verdict, "IdealOnly");
    let scad = issue(&fixture("scadnano-two-helix.sc"), None).unwrap();
    assert_eq!(scad.verdict, "IdealOnly");
    let fold = issue(&fixture("foldnano-two-helix.fn.json"), None).unwrap();
    assert_eq!(fold.verdict, "IdealOnly");
}

#[test]
fn shipped_corpus_design_issues() {
    let bp = fixture("108_2022_Edinburgh_Capsule.json");
    let cert = issue(&bp, None).unwrap();
    assert_eq!(cert.verdict, "IdealOnly");
    verify(&bp, None, &cert.bytes).unwrap();
}
