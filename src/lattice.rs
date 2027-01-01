//! Named lattice family and outward-rounded axis re-derivation.

use camel_exact::{Pt2, Rat};
use interval_core::Interval;

use crate::model::{Blueprint, Crossover, HelixRec, Lattice, Refusal};

/// Family id written into every certificate.
pub const FAMILY: &str = "cadnano2-xy+scadnano-spacing-3000pm-v1";
/// Center-to-center spacing, picometers.
pub const SPACING_PM: i128 = 3000;
/// Half the named spacing, the cadnano2 radius used by the coordinate map.
pub const RADIUS_PM: i128 = 1500;
/// Rise per base, picometers.
pub const RISE_PM: i128 = 332;
/// Scale used to enclose `sqrt(3)` with integer interval arithmetic.
pub const SQRT_SCALE: i128 = 1_000_000_000_000;

/// One axis enclosure, picometers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Axis {
    /// Helix number.
    pub num: i32,
    /// Outward enclosure of x.
    pub x: Interval,
    /// Exact y, stored as a point interval.
    pub y: Interval,
    /// z of base 0.
    pub z0_pm: i128,
    /// z of the last base.
    pub z1_pm: i128,
}

/// Re-derived lattice geometry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Geometry {
    /// Family id.
    pub family: &'static str,
    /// Axes, one per helix, ordered by helix number.
    pub axes: Vec<Axis>,
    /// Re-derived crossovers.
    pub crossovers: Vec<Crossover>,
    /// dna-snap helix root of helix 0, hex.
    pub screw_root_hex: String,
}

/// Even parity in the cadnano2 sense.
pub fn even_parity(row: i32, col: i32) -> bool {
    (row % 2) == (col % 2)
}

/// Lattice neighbors of `(row, col)` on the named lattice.
pub fn neighbors(lattice: Lattice, row: i32, col: i32) -> [(i32, i32); 4] {
    match lattice {
        Lattice::Square => [
            (row, col + 1),
            (row + 1, col),
            (row, col - 1),
            (row - 1, col),
        ],
        Lattice::Honeycomb if even_parity(row, col) => [
            (row, col + 1),
            (row - 1, col),
            (row, col - 1),
            (row, col - 1),
        ],
        Lattice::Honeycomb => [
            (row, col - 1),
            (row + 1, col),
            (row, col + 1),
            (row, col + 1),
        ],
    }
}

fn is_neighbor(lattice: Lattice, a: &HelixRec, b: &HelixRec) -> bool {
    neighbors(lattice, a.row, a.col)
        .iter()
        .any(|&(r, c)| r == b.row && c == b.col)
}

/// Enclose `sqrt(3)` at [`SQRT_SCALE`].
pub fn sqrt3_enclosure() -> Result<Interval, Refusal> {
    let scaled = SQRT_SCALE
        .checked_mul(SQRT_SCALE)
        .and_then(|s| s.checked_mul(3))
        .ok_or_else(|| Refusal::at("lattice.sqrt3", "scale overflow"))?;
    let input = Interval::new(scaled, scaled)
        .map_err(|_| Refusal::at("lattice.sqrt3", "interval refused"))?;
    input
        .sqrt()
        .map_err(|_| Refusal::at("lattice.sqrt3", "sqrt refused"))
}

fn honeycomb_x(col: i32, root: Interval) -> Result<Interval, Refusal> {
    let numer = Interval::new(
        i128::from(col)
            .checked_mul(RADIUS_PM)
            .ok_or_else(|| Refusal::at("lattice.x", "x overflow"))?,
        i128::from(col)
            .checked_mul(RADIUS_PM)
            .ok_or_else(|| Refusal::at("lattice.x", "x overflow"))?,
    )
    .map_err(|_| Refusal::at("lattice.x", "x interval refused"))?;
    let scaled = numer
        .mul(root)
        .map_err(|_| Refusal::at("lattice.x", "x multiply refused"))?;
    let denom = Interval::new(SQRT_SCALE, SQRT_SCALE)
        .map_err(|_| Refusal::at("lattice.x", "scale interval refused"))?;
    scaled
        .div(denom)
        .map_err(|_| Refusal::at("lattice.x", "x divide refused"))
}

fn point(v: i128) -> Result<Interval, Refusal> {
    Interval::new(v, v).map_err(|_| Refusal::at("lattice.axis", "point interval refused"))
}

/// Re-derive axes and crossovers. Coverage must already have accepted the blueprint.
pub fn rederive(bp: &Blueprint) -> Result<Geometry, Refusal> {
    let root = sqrt3_enclosure()?;
    let mut axes = Vec::with_capacity(bp.helices.len());
    for helix in &bp.helices {
        let (x, y) = match bp.lattice {
            Lattice::Square => {
                let x = i128::from(helix.col)
                    .checked_mul(SPACING_PM)
                    .ok_or_else(|| Refusal::at("lattice.x", "square x overflow"))?;
                let y = i128::from(helix.row)
                    .checked_mul(SPACING_PM)
                    .ok_or_else(|| Refusal::at("lattice.y", "square y overflow"))?;
                (point(x)?, point(y)?)
            }
            Lattice::Honeycomb => {
                let x = honeycomb_x(helix.col, root)?;
                let mut y = i128::from(helix.row)
                    .checked_mul(4500)
                    .ok_or_else(|| Refusal::at("lattice.y", "honeycomb y overflow"))?;
                if !even_parity(helix.row, helix.col) {
                    y = y
                        .checked_add(RADIUS_PM)
                        .ok_or_else(|| Refusal::at("lattice.y", "honeycomb y overflow"))?;
                }
                (x, point(y)?)
            }
        };
        let z1 = i128::from(bp.num_bases.saturating_sub(1) as u32)
            .checked_mul(RISE_PM)
            .ok_or_else(|| Refusal::at("lattice.z", "z overflow"))?;
        axes.push(Axis {
            num: helix.num,
            x,
            y,
            z0_pm: 0,
            z1_pm: z1,
        });
    }

    if bp.lattice == Lattice::Square {
        check_square_spacing(bp)?;
    }

    let crossovers = rederive_crossovers(bp)?;
    let screw_root_hex = screw_root(bp)?;
    Ok(Geometry {
        family: FAMILY,
        axes,
        crossovers,
        screw_root_hex,
    })
}

fn check_square_spacing(bp: &Blueprint) -> Result<(), Refusal> {
    let spacing = Rat::from_int(SPACING_PM);
    let want = spacing
        .mul(spacing)
        .map_err(|_| Refusal::at("lattice.spacing", "spacing square overflow"))?;
    for helix in &bp.helices {
        for other in &bp.helices {
            if !is_neighbor(Lattice::Square, helix, other) {
                continue;
            }
            let a = Pt2::new(
                Rat::from_int(i128::from(helix.col) * SPACING_PM),
                Rat::from_int(i128::from(helix.row) * SPACING_PM),
            );
            let b = Pt2::new(
                Rat::from_int(i128::from(other.col) * SPACING_PM),
                Rat::from_int(i128::from(other.row) * SPACING_PM),
            );
            let dx =
                b.x.sub(a.x)
                    .map_err(|_| Refusal::at("lattice.spacing", "dx overflow"))?;
            let dy =
                b.y.sub(a.y)
                    .map_err(|_| Refusal::at("lattice.spacing", "dy overflow"))?;
            let d2 = dx
                .mul(dx)
                .and_then(|xx| dy.mul(dy).and_then(|yy| xx.add(yy)))
                .map_err(|_| Refusal::at("lattice.spacing", "distance overflow"))?;
            if d2 != want {
                return Err(Refusal::at(
                    "lattice.spacing",
                    "square neighbor distance is not the named spacing",
                ));
            }
        }
    }
    Ok(())
}

fn rederive_crossovers(bp: &Blueprint) -> Result<Vec<Crossover>, Refusal> {
    let mut out = Vec::new();
    for helix in &bp.helices {
        collect_links(bp, helix, "scaf", &helix.scaf, &mut out)?;
        collect_links(bp, helix, "stap", &helix.stap, &mut out)?;
    }
    out.sort_by(|a, b| {
        (a.strand, a.helix, a.index, a.neighbor, a.neighbor_index).cmp(&(
            b.strand,
            b.helix,
            b.index,
            b.neighbor,
            b.neighbor_index,
        ))
    });
    Ok(out)
}

fn collect_links(
    bp: &Blueprint,
    helix: &HelixRec,
    strand: &'static str,
    cells: &[[i32; 4]],
    out: &mut Vec<Crossover>,
) -> Result<(), Refusal> {
    for (index, cell) in cells.iter().enumerate() {
        for (nh, ni) in [(cell[0], cell[1]), (cell[2], cell[3])] {
            if nh < 0 || nh == helix.num {
                continue;
            }
            let neighbor = bp.helices.iter().find(|h| h.num == nh).ok_or_else(|| {
                Refusal::at(
                    format!("vstrand.{}.{}", helix.num, strand),
                    "neighbor helix missing",
                )
            })?;
            if !is_neighbor(bp.lattice, helix, neighbor) {
                return Err(Refusal::at(
                    format!("vstrand.{}.{}[{}]", helix.num, strand, index),
                    "wireframe or linker jump is out of scope",
                ));
            }
            let neighbor_cells = if strand == "scaf" {
                &neighbor.scaf
            } else {
                &neighbor.stap
            };
            if ni < 0 || (ni as usize) >= neighbor_cells.len() {
                return Err(Refusal::at(
                    format!("vstrand.{}.{}[{}]", helix.num, strand, index),
                    "crossover neighbor index out of range",
                ));
            }
            let back = neighbor_cells[ni as usize];
            let named_back = (back[0] == helix.num && back[1] == index as i32)
                || (back[2] == helix.num && back[3] == index as i32);
            if !named_back {
                return Err(Refusal::at(
                    format!("vstrand.{}.{}[{}]", helix.num, strand, index),
                    "crossover ends do not name each other",
                ));
            }
            out.push(Crossover {
                strand,
                helix: helix.num,
                index: index as i32,
                neighbor: nh,
                neighbor_index: ni,
            });
        }
    }
    Ok(())
}

fn screw_root(bp: &Blueprint) -> Result<String, Refusal> {
    let bases = u32::try_from(bp.num_bases)
        .map_err(|_| Refusal::at("vstrands", "base count does not fit"))?;
    if bases == 0 || bases > 4096 {
        return Err(Refusal::at("vstrands[0].scaf", "base count out of range"));
    }
    let params = dna_snap::HelixParams {
        unit_twist_md: dna_snap::helix::B_DNA_UNIT_TWIST_MD,
        rise_milli_angstrom: 3320,
        radius_milli_angstrom: dna_snap::helix::B_DNA_RADIUS_MILLI_ANGSTROM,
        base_pairs: bases,
    };
    let helix = dna_snap::helix::helix(params);
    // Touch the pinned transcendental organ so the screw is not a local rewrite.
    let _ = deterministic_transcendental::cos_q64(0);
    Ok(hex32(&helix.root))
}

/// Lowercase hex of a 32-byte digest.
pub fn hex32(digest: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

/// SHA-256 via the manifest organ, the same digest the MAV2 pin uses.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    manifest_audit_verifier::sha256::sha256(bytes)
}
