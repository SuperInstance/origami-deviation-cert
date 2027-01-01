//! The integer blueprint record shared by the three input subsets.

/// Which lattice the blueprint names or implies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lattice {
    /// cadnano square lattice, period 32.
    Square,
    /// cadnano honeycomb lattice, period 21.
    Honeycomb,
}

impl Lattice {
    /// Stable family label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Lattice::Square => "square",
            Lattice::Honeycomb => "honeycomb",
        }
    }
}

/// One helix on the named lattice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HelixRec {
    /// Helix number.
    pub num: i32,
    /// Lattice row.
    pub row: i32,
    /// Lattice column.
    pub col: i32,
    /// Scaffold links, one per base: `[five_vh, five_idx, three_vh, three_idx]`.
    pub scaf: Vec<[i32; 4]>,
    /// Staple links, same shape as `scaf`.
    pub stap: Vec<[i32; 4]>,
    /// Insertion loop length at each base. Zero means no insertion.
    pub loops: Vec<i32>,
    /// Skip flags. Zero means no deletion.
    pub skips: Vec<i32>,
}

/// A parsed blueprint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blueprint {
    /// Input subset that produced this record.
    pub format: &'static str,
    /// Design name, if the input carried one.
    pub name: String,
    /// Named or inferred lattice.
    pub lattice: Lattice,
    /// Bases per helix.
    pub num_bases: usize,
    /// Helices, sorted by `num` in the canonical record.
    pub helices: Vec<HelixRec>,
    /// Coverage markers found on the input.
    pub markers: Vec<String>,
}

/// One re-derived crossover endpoint pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crossover {
    /// `scaf` or `stap`.
    pub strand: &'static str,
    /// Helix number of this end.
    pub helix: i32,
    /// Base index of this end.
    pub index: i32,
    /// Neighbor helix.
    pub neighbor: i32,
    /// Neighbor base index.
    pub neighbor_index: i32,
}

/// Why a blueprint was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// Exact field path.
    pub field: String,
    /// Closed reason.
    pub reason: String,
}

impl Refusal {
    /// Build a refusal that names the field.
    pub fn at(field: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            reason: reason.into(),
        }
    }
}
