//! Issue and re-derive a deviation certificate.

use interval_core::Interval;
use receipt_ledger::{payload_sha256, Hlc, Ledger, Receipt, Verdict};

use crate::json::{canonical_bytes, parse_json, Json};
use crate::lattice::{hex32, rederive, sha256, Axis, Geometry, FAMILY, RISE_PM, SPACING_PM};
use crate::model::{Blueprint, Refusal};
use crate::parse::{blueprint_digest_hex, coverage, parse_blueprint};

/// Certificate schema tag.
pub const SCHEMA: &str = "origami-deviation-cert/1";

/// One claimed axis, integer picometers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimAxis {
    /// Helix number.
    pub num: i32,
    /// Claimed x.
    pub x_pm: i128,
    /// Claimed y.
    pub y_pm: i128,
}

/// Optional claim sidecar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    /// Named pass bound, picometers.
    pub bound_pm: i128,
    /// Claimed axes.
    pub axes: Vec<ClaimAxis>,
}

/// Issued certificate bytes and the verdict they carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate {
    /// Canonical certificate bytes.
    pub bytes: Vec<u8>,
    /// `IdealOnly`, `Pass`, `Fail`, or `OutOfScope`.
    pub verdict: String,
}

/// Parse a claim sidecar. Absent claim is `None`.
pub fn parse_claim(bytes: &[u8]) -> Result<Claim, Refusal> {
    let text =
        std::str::from_utf8(bytes).map_err(|_| Refusal::at("claim", "claim is not UTF-8"))?;
    let json = parse_json(text).map_err(|e| Refusal::at(e.field, e.message))?;
    let bound = json
        .get("bound_pm")
        .and_then(Json::as_int)
        .ok_or_else(|| Refusal::at("bound_pm", "bound_pm must be an integer"))?;
    if bound < 0 {
        return Err(Refusal::at("bound_pm", "bound_pm must be >= 0"));
    }
    let axes_json = json
        .get("axes")
        .and_then(Json::as_arr)
        .ok_or_else(|| Refusal::at("axes", "axes must be an array"))?;
    let mut axes = Vec::new();
    for (i, item) in axes_json.iter().enumerate() {
        let num = item
            .get("num")
            .and_then(Json::as_int)
            .and_then(|v| i32::try_from(v).ok())
            .ok_or_else(|| Refusal::at(format!("axes[{i}].num"), "num must be an integer"))?;
        let x_pm = item
            .get("x_pm")
            .and_then(Json::as_int)
            .ok_or_else(|| Refusal::at(format!("axes[{i}].x_pm"), "x_pm must be an integer"))?;
        let y_pm = item
            .get("y_pm")
            .and_then(Json::as_int)
            .ok_or_else(|| Refusal::at(format!("axes[{i}].y_pm"), "y_pm must be an integer"))?;
        axes.push(ClaimAxis { num, x_pm, y_pm });
    }
    Ok(Claim {
        bound_pm: bound,
        axes,
    })
}

/// Issue a certificate from blueprint bytes and an optional claim.
pub fn issue(blueprint: &[u8], claim: Option<&[u8]>) -> Result<Certificate, Refusal> {
    let built = build(blueprint, claim)?;
    Ok(Certificate {
        bytes: built.bytes,
        verdict: built.verdict,
    })
}

/// Re-derive the certificate and refuse a stored verdict that does not match.
pub fn verify(
    blueprint: &[u8],
    claim: Option<&[u8]>,
    stored: &[u8],
) -> Result<Certificate, Refusal> {
    let built = build(blueprint, claim)?;
    if built.bytes != stored {
        return Err(Refusal::at(
            "certificate",
            "stored certificate does not match re-derivation",
        ));
    }
    let text = std::str::from_utf8(stored)
        .map_err(|_| Refusal::at("certificate", "certificate is not UTF-8"))?;
    let json = parse_json(text).map_err(|e| Refusal::at(e.field, e.message))?;
    let stored_verdict = json
        .get("verdict")
        .and_then(Json::as_str)
        .ok_or_else(|| Refusal::at("verdict", "stored verdict missing"))?;
    if stored_verdict != built.verdict {
        return Err(Refusal::at(
            "verdict",
            "stored verdict does not match re-derivation",
        ));
    }
    Ok(Certificate {
        bytes: built.bytes,
        verdict: built.verdict,
    })
}

struct Built {
    bytes: Vec<u8>,
    verdict: String,
}

fn build(blueprint: &[u8], claim: Option<&[u8]>) -> Result<Built, Refusal> {
    let bp = parse_blueprint(blueprint)?;
    coverage(&bp)?;
    let geom = rederive(&bp)?;
    let claim = match claim {
        Some(bytes) => Some(parse_claim(bytes)?),
        None => None,
    };
    let (verdict, deviations) = score(&geom, claim.as_ref())?;
    let blueprint_sha = blueprint_digest_hex(blueprint)?;
    let ledger_root = ledger_root(&blueprint_sha, &verdict)?;
    let mav = mav2(&blueprint_sha)?;
    manifest_audit_verifier::parse_manifest(&mav)
        .map_err(|e| Refusal::at("mav2", format!("manifest refused: {e:?}")))?;
    let payload = certificate_json(
        &bp,
        &geom,
        claim.as_ref(),
        &verdict,
        &deviations,
        &blueprint_sha,
        &ledger_root,
        &mav,
        None,
    );
    let payload_bytes = canonical_bytes(&payload);
    let dcert = determinism_envelope(&payload_bytes)?;
    let full = certificate_json(
        &bp,
        &geom,
        claim.as_ref(),
        &verdict,
        &deviations,
        &blueprint_sha,
        &ledger_root,
        &mav,
        Some(&dcert),
    );
    Ok(Built {
        bytes: canonical_bytes(&full),
        verdict,
    })
}

/// One helix deviation: helix number, outward dx, outward dy, picometers.
type DeviationRow = (i32, i128, i128);

fn score(geom: &Geometry, claim: Option<&Claim>) -> Result<(String, Vec<DeviationRow>), Refusal> {
    let Some(claim) = claim else {
        return Ok(("IdealOnly".to_string(), Vec::new()));
    };
    let mut deviations = Vec::new();
    let mut pass = true;
    for axis in &geom.axes {
        let claimed = claim
            .axes
            .iter()
            .find(|c| c.num == axis.num)
            .ok_or_else(|| Refusal::at(format!("axes.{}", axis.num), "claim missing helix"))?;
        let dx = deviation_high(claimed.x_pm, axis.x)?;
        let dy = deviation_high(claimed.y_pm, axis.y)?;
        if dx > claim.bound_pm || dy > claim.bound_pm {
            pass = false;
        }
        deviations.push((axis.num, dx, dy));
    }
    if claim.axes.len() != geom.axes.len() {
        return Err(Refusal::at(
            "axes",
            "claim helix count differs from blueprint",
        ));
    }
    Ok((
        if pass {
            "Pass".to_string()
        } else {
            "Fail".to_string()
        },
        deviations,
    ))
}

fn deviation_high(claimed: i128, ideal: Interval) -> Result<i128, Refusal> {
    if ideal.contains(claimed) {
        return Ok(0);
    }
    let low = if claimed < ideal.low {
        ideal
            .low
            .checked_sub(claimed)
            .ok_or_else(|| Refusal::at("deviation", "deviation overflow"))?
    } else {
        claimed
            .checked_sub(ideal.high)
            .ok_or_else(|| Refusal::at("deviation", "deviation overflow"))?
    };
    let high = if claimed < ideal.low {
        ideal
            .high
            .checked_sub(claimed)
            .ok_or_else(|| Refusal::at("deviation", "deviation overflow"))?
    } else {
        claimed
            .checked_sub(ideal.low)
            .ok_or_else(|| Refusal::at("deviation", "deviation overflow"))?
    };
    Ok(low.max(high))
}

fn ledger_root(blueprint_sha: &str, verdict: &str) -> Result<String, Refusal> {
    let mut ledger = Ledger::with_genesis(b"origami-deviation-cert/1");
    let ts = Hlc::new(0, 0)
        .ok_or_else(|| Refusal::at("ledger", "timestamp refused"))?
        .0;
    let decision = match verdict {
        "Pass" | "IdealOnly" => Verdict::Accept,
        "Fail" => Verdict::refuse(receipt_ledger::Refusal::Inconsistent),
        _ => Verdict::refuse(receipt_ledger::Refusal::Malformed),
    };
    let receipt = Receipt::new(
        "origami-deviation-cert",
        "rederive",
        payload_sha256(format!("{blueprint_sha}:{verdict}").as_bytes()),
        decision,
        ts,
        None,
    );
    ledger
        .push(receipt)
        .map_err(|_| Refusal::at("ledger", "receipt refused"))?;
    ledger
        .verify(None)
        .map_err(|_| Refusal::at("ledger", "ledger verify failed"))?;
    Ok(hex32(&ledger.root()))
}

fn mav2(blueprint_sha: &str) -> Result<String, Refusal> {
    let files = vec![("blueprint.canon".to_string(), parse_hex32(blueprint_sha)?)];
    let tree = manifest_audit_verifier::tree_digest_hex(&files);
    Ok(format!(
        "MAV2\nmanifest origami-deviation-cert@0.1.0\nschema origami-deviation-cert/manifest/v1\ngenerated_ms 0\nprovides origami-deviation-cert@0.1.0 artifact blueprint.canon sha256 {blueprint_sha} schema origami-deviation-cert/blueprint/v1\ntree blueprint root=blueprint files=1 sha256={tree}\n"
    ))
}

fn parse_hex32(hex: &str) -> Result<[u8; 32], Refusal> {
    if hex.len() != 64 {
        return Err(Refusal::at("sha256", "digest length"));
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
            .map_err(|_| Refusal::at("sha256", "digest hex"))?;
    }
    Ok(out)
}

fn determinism_envelope(payload: &[u8]) -> Result<String, Refusal> {
    let digest = hex32(&sha256(payload));
    let body = determinism_cert::json::Json::Obj(vec![
        (
            "claim".into(),
            determinism_cert::json::Json::Obj(vec![
                (
                    "class".into(),
                    determinism_cert::json::Json::Str("bitwise".into()),
                ),
                ("bound".into(), determinism_cert::json::Json::Null),
            ]),
        ),
        (
            "fixture_kind".into(),
            determinism_cert::json::Json::Str("measured".into()),
        ),
        (
            "artefact".into(),
            determinism_cert::json::Json::Obj(vec![
                (
                    "name".into(),
                    determinism_cert::json::Json::Str("origami-deviation-payload".into()),
                ),
                (
                    "dtype".into(),
                    determinism_cert::json::Json::Str("u8".into()),
                ),
                (
                    "count".into(),
                    determinism_cert::json::Json::Int(payload.len() as i128),
                ),
                (
                    "by_construction".into(),
                    determinism_cert::json::Json::Bool(true),
                ),
            ]),
        ),
        (
            "devices".into(),
            determinism_cert::json::Json::Arr(vec![
                device("run-a", &digest),
                device("run-b", &digest),
            ]),
        ),
    ]);
    let (env, _) =
        determinism_cert::cert::issue(&body).map_err(|e| Refusal::at("determinism", e))?;
    let report = determinism_cert::cert::verify(&env);
    if !report.ok {
        return Err(Refusal::at(
            "determinism",
            format!("determinism verify failed: {:?}", report.errors),
        ));
    }
    Ok(env.canonical())
}

fn device(id: &str, digest: &str) -> determinism_cert::json::Json {
    determinism_cert::json::Json::Obj(vec![
        ("id".into(), determinism_cert::json::Json::Str(id.into())),
        (
            "platform".into(),
            determinism_cert::json::Json::Str("origami-deviation-cert rederive".into()),
        ),
        (
            "output_sha256".into(),
            determinism_cert::json::Json::Str(digest.into()),
        ),
    ])
}

#[allow(clippy::too_many_arguments)]
fn certificate_json(
    bp: &Blueprint,
    geom: &Geometry,
    claim: Option<&Claim>,
    verdict: &str,
    deviations: &[DeviationRow],
    blueprint_sha: &str,
    ledger_root: &str,
    mav: &str,
    dcert: Option<&str>,
) -> Json {
    let mut axes = Vec::new();
    for axis in &geom.axes {
        axes.push(axis_json(axis));
    }
    let mut xo = Vec::new();
    for c in &geom.crossovers {
        xo.push(Json::Obj(vec![
            ("helix".into(), Json::Int(i128::from(c.helix))),
            ("index".into(), Json::Int(i128::from(c.index))),
            ("neighbor".into(), Json::Int(i128::from(c.neighbor))),
            (
                "neighbor_index".into(),
                Json::Int(i128::from(c.neighbor_index)),
            ),
            ("strand".into(), Json::Str(c.strand.to_string())),
        ]));
    }
    let mut dev = Vec::new();
    for (num, dx, dy) in deviations {
        dev.push(Json::Obj(vec![
            ("dx_pm".into(), Json::Int(*dx)),
            ("dy_pm".into(), Json::Int(*dy)),
            ("num".into(), Json::Int(i128::from(*num))),
        ]));
    }
    let mut fields = vec![
        ("axes".into(), Json::Arr(axes)),
        (
            "blueprint_sha256".into(),
            Json::Str(blueprint_sha.to_string()),
        ),
        (
            "bound_pm".into(),
            Json::Int(claim.map(|c| c.bound_pm).unwrap_or(0)),
        ),
        ("coverage".into(), Json::Str("in-scope".into())),
        ("crossovers".into(), Json::Arr(xo)),
        ("deviations".into(), Json::Arr(dev)),
        ("family".into(), Json::Str(FAMILY.to_string())),
        ("format".into(), Json::Str(bp.format.to_string())),
        ("lattice".into(), Json::Str(bp.lattice.as_str().to_string())),
        ("ledger_root".into(), Json::Str(ledger_root.to_string())),
        ("mav2".into(), Json::Str(mav.to_string())),
        ("plane_index_legality".into(), Json::Str("unchecked".into())),
        ("rise_pm".into(), Json::Int(RISE_PM)),
        ("schema".into(), Json::Str(SCHEMA.to_string())),
        ("screw_root".into(), Json::Str(geom.screw_root_hex.clone())),
        ("spacing_pm".into(), Json::Int(SPACING_PM)),
        ("verdict".into(), Json::Str(verdict.to_string())),
    ];
    if let Some(dcert) = dcert {
        fields.push(("determinism".into(), Json::Str(dcert.to_string())));
    }
    Json::Obj(fields)
}

fn axis_json(axis: &Axis) -> Json {
    Json::Obj(vec![
        ("num".into(), Json::Int(i128::from(axis.num))),
        ("x_hi_pm".into(), Json::Int(axis.x.high)),
        ("x_lo_pm".into(), Json::Int(axis.x.low)),
        ("y_hi_pm".into(), Json::Int(axis.y.high)),
        ("y_lo_pm".into(), Json::Int(axis.y.low)),
        ("z0_pm".into(), Json::Int(axis.z0_pm)),
        ("z1_pm".into(), Json::Int(axis.z1_pm)),
    ])
}
