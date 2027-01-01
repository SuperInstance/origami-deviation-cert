# origami-deviation-cert 0.1.0 — RESULTS

Evidence labels: `[measured]` observed on this machine; `[design]` a choice;
`[verified-by-fetch]` a source opened for this crate; `[CouldNotLook]` the
input was not in hand.

Pre-registration `PRE-REGISTRATION.md` sha256
`d71d2b4a9c3650801a3c9c2b0e544bfc369fdec0cf9291029ca56d9d40ec3259`.
The sidecar still matches. Kill text was not edited after the freeze.

## 1. Pre-registered kills

Denominators are the named fixtures in `tests/kills.rs`. A kill holds only
when every named fixture behaves as frozen.

| kill | result | denominator |
|---|---|---|
| K1 float at `vstrands[0].row` refused and the field is named | held | 1/1 |
| K1 missing `vstrands` refused and the field is named | held | 1/1 |
| K1 non-canonical pretty blueprint refused by `require_canonical` | held | 1/1 |
| K1 canonical square fixture accepted by `require_canonical` | held | 1/1 |
| K2 curved-path marker refused by the coverage manifest | held | 1/1 |
| K2 scaffold jump to a non-neighbor helix refused | held | 1/1 |
| K2 insertion fixture refused | held | 1/1 |
| K3 square claim equal to the re-derived axis, `bound_pm = 0` | Pass | 1/1 |
| K3 square claim shifted by 1000 pm, `bound_pm = 0` | Fail | 1/1 |
| K4 two issues of the same input | byte-identical | 1/1 |
| K5 stored `Fail` rewritten to `Pass` | rejected | 1/1 |

Kill status: held. 11/11 integration tests and 2/2 doctests passed on
rustc 1.86.0 and on rustc 1.99.1 `[measured]`.

## 2. Gates

| gate | result |
|---|---|
| `cargo +1.86.0 test --locked` | 11/11 integration, 2/2 doctests |
| `cargo test --locked` on rustc 1.99.1 | 11/11 integration, 2/2 doctests |
| `cargo +1.101.0 clippy --all-targets --locked -- -D warnings` | clean |
| `cargo +1.101.0 fmt --check` | clean |

MSRV is 1.86, the maximum of the composed organs. The lockfile is version 4.
MSRV is not below 1.78, so a version-3 lockfile is not required.

## 3. Named family and the outward enclosure

Family `cadnano2-xy+scadnano-spacing-3000pm-v1` `[design]`. Spacing 3000 pm,
radius 1500 pm, rise 332 pm. `sqrt(3)` is enclosed by `interval-core` at
scale `10^12` `[measured]`:

| quantity | value |
|---|---|
| scaled `sqrt(3)` low | 1732050807568 |
| scaled `sqrt(3)` high | 1732050807569 |
| width | 1 |

On the honeycomb fixture, helix 1 sits at column 1. The re-derived `x`
enclosure is `[2598, 2599]` pm `[measured]`. The high endpoint is the
outward one. cadnano2's float `root3 = 1.732051` is not used.

Square fixture axes are points: helix 0 at `(0, 0)`, helix 1 at `(0, 3000)`
`[measured]`. The shipped capsule, helix 0 at row 18 column 22, re-derives
to `(66000, 54000)` pm, and `z` of the last of 192 bases is 63412 pm
`[measured]`.

## 4. Certificate goldens

Two issues of each input produced the same bytes `[measured]`.

| input | verdict | bytes | sha256 |
|---|---|---|---|
| `square-two-helix.canonical.json`, no claim | IdealOnly | 2911 | `29969ec1e4a16a623718172b5ab57e007ae88f8143f453143b711875f67f7899` |
| `honeycomb-two-helix.canonical.json`, no claim | IdealOnly | 2918 | `72f26c3949460075b93c4832ee8e8bd68c935648ba75d8d218aa7ed43d1cdf68` |
| `108_2022_Edinburgh_Capsule.json`, no claim | IdealOnly | 16059 | `c39a8e6babf1531cdbbc8873f781bad8a97369146df17b199861fe5946e8e6d8` |
| square fixture + ideal claim | Pass | 2965 | `ba69547fe6286eb6991173c00654aa19e05f75955dcf3ca3dab15fe397a63704` |
| square fixture + 1000 pm shift | Fail | 2968 | `d74079f00322c9a9515ac07d58b336f70028dcf043cf373d0378cf4893898d7d` |

A bare blueprint is `IdealOnly`. It is not a deviation pass.

## 5. Corpus score

Zenodo `10.5281/zenodo.25210035`, MIT. The archives were in scratch and
matched `SHA256SUMS.txt` before the freeze. The full archives are not in
this crate. One real design is shipped:
`fixtures/108_2022_Edinburgh_Capsule.json`, sha256
`f634a93ea839cf765af777fdf3b86fdbf16d8c389831b62244cd8c17e2d8efa7`,
73690 bytes. That design issued `IdealOnly` and `verify` accepted the
bytes `[measured]`.

Score command: `score_corpus` on the extracted directories `[measured]`.
A design is certifiable only when parse succeeds, coverage is in scope,
and ideal re-derivation succeeds.

Coverage walks helices in number order and stops at the first refusal.
A design can contain both an indel and a non-neighbor link. The first
refusal and the separate presence counts are both printed.

### curated120, denominator 120

| count | value |
|---|---|
| certifiable | 37/120 |
| first refusal is an insertion or a deletion | 53/120 |
| first refusal is a wireframe or coverage jump | 30/120 |
| designs that contain any indel | 64/120 |
| designs that contain any non-neighbor link | 53/120 |
| designs that contain both | 34/120 |
| parse refused | 0/120 |
| other verdict | 0/120 |

37 + 53 + 30 = 120. Of the 34 designs that contain both, 11/120 hit the
wireframe refusal first, so the first-refusal indel count is 53/120 while
the presence count is 64/120.

The pre-freeze inventory recorded 37/120 clean, 64/120 indel, and 53/120
non-neighbor. Those presence counts match this score. The inventory was
not a crate result.

Lattice split of the same 120 files: 49 square, 71 honeycomb `[measured]`.

### synlib250, denominator 250

| count | value |
|---|---|
| certifiable | 0/250 |
| first refusal is an insertion or a deletion | 0/250 |
| first refusal is a wireframe or coverage jump | 250/250 |
| designs that contain any indel | 0/250 |
| designs that contain any non-neighbor link | 250/250 |
| parse refused | 0/250 |

The honest negative is 0/250. Every synlib design has a scaffold or staple
link to a helix that is not a cadnano lattice neighbor. The coverage
manifest refuses the design. No helix axis is certified.

### Inputs that were not scored as blueprints

`benchmark-designs/helix-axes/curated_helix_axes.json` is float simulation
output. The parser refused it at field `quantum` with `float literal
refused` `[measured]`. It was not compared with a re-derived axis.

Real scadnano `.sc` exports and real Foldnano exports were not in the
deposit `[CouldNotLook]`. The crate accepts only the documented integer
fixture subsets `scadnano-two-helix.sc` and `foldnano-two-helix.fn.json`.
Those two fixtures issued `IdealOnly` `[measured]`.

## 6. Organs

Current crates.io versions, re-read for this report `[measured]`:

| crate | version | role here |
|---|---|---|
| dna-snap | 0.1.0 | screw pin, twist 34300 millidegree |
| interval-core | 0.1.4 | outward `sqrt(3)` and axis enclosure |
| deterministic-transcendental | 0.1.2 | pinned with the dna-snap screw |
| camel-exact | 0.2.0 | square neighbor distance squared equals `3000^2` |
| receipt-ledger | 0.2.2 | one receipt, ledger root in the certificate |
| manifest-audit-verifier | 0.1.1 | MAV2 parse and SHA-256 |
| determinism-cert | 0.2.0 | bitwise envelope over the payload digest |
| bvh-canon | 0.1.1 | canonical-parser pattern, not a dependency |
| polyglot-conformance | 0.1.1 | canonical-parser pattern, not a dependency |

`origami-deviation-cert` returned HTTP 404 on crates.io.

Lock resolution `[measured]`:

- `honest-core` resolved to 0.1.2. crates.io current is 0.1.4.
  `receipt-ledger` 0.2.2 requires `honest-core =0.1.2`, so 0.1.4 cannot
  enter this graph.
- `interval-core` resolved to 0.1.4 only. dna-snap 0.1.0 asks for
  `interval-core` 0.1.3 with a caret requirement, which 0.1.4 satisfies.
- `weight-journal` 0.1.2 and `dyadic-exact` 0.1.0 arrive through
  receipt-ledger and determinism-cert.

The lockfile holds 11 packages. None is a third-party crate.

## 7. What the certificate does not say

- Crossover plane-index legality is unchecked. The certificate writes
  `plane_index_legality: unchecked`.
- The 3000 pm spacing is a CAD family. It is not a measured helix spacing.
- A folded structure is not compared with a microscope map.
- Insertions, deletions, curved paths, and wireframe linkers are refused.
  They are not partially certified.
- Odd-helix strand direction does not move the axis. Base index `i` maps
  to `z = i * 332` pm.

## 8. Blast radius

New crate. 0 consumers in this repository. The only tree mention found is
the roadmap line that named the task. Nothing was published.
