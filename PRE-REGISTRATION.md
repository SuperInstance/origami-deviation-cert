# PRE-REGISTRATION — origami-deviation-cert 0.1.0

Frozen before the first test run of this crate.
Worktree: `/home/proart/tmp/wt-grok7-origami`
Branch: `grok/grok7-origami-20261231`
This file is not edited after the sha256 sidecar is recorded. Kill text is never retuned.

Evidence labels: `[measured]` observed on this machine; `[design]` a choice, not an observation; `[inferred]` a reading of sources, not a run; `[verified-by-fetch]` a source opened this session; `[CouldNotLook]` the input was not in hand.

## Consult before freeze

Claude haiku (`deepinfra/anthropic/claude-haiku-4-5`) reviewed the draft. Output: `/home/proart/tmp/grok7-origami-consult-claude.txt`. Changes folded in before this freeze:

- Honeycomb `x` is stated for both parities. `x = col * radius_pm * sqrt(3)` in every case. `y` depends on parity. Both parities are legal; corpus designs use both.
- `num_bases` is the length of `vstrands[0].scaf`. Every helix must carry the same `scaf`, `stap`, `loop`, and `skip` length. A mismatch is refused at that field.
- Lattice inference follows cadnano 2.5: `% 32 == 0` is square, else `% 21 == 0` is honeycomb, else refuse. Square is checked first. A length divisible by both 672 is square. The corpus has 0 such designs `[measured]`.
- Odd-helix strand direction does not move the axis. Neighbor checks use row/col adjacency only. Base index `i` maps to `z = i * rise_pm`. The reversed physical direction of odd helices is disclosed and is not applied to `z`.
- Crossover plane-index legality is not claimed in 0.1.0. A passing certificate does not say the crossover sits on a cadnano preferred plane.
- The pass bound is decided: named `bound_pm`, default 0. A claimed axis passes only when the outward deviation high endpoint is `<= bound_pm`. A planted shift outside that bound fails. A bare blueprint with no claim is `IdealOnly`, not a deviation pass.
- The named family is split in the label: coordinate formulas are cadnano2 `latticeCoordToPositionXY`; the physical scale is scadnano Geometry default center spacing 3000 pm, so `radius_pm = 1500`. cadnano2 itself ships an abstract radius; this crate does not claim cadnano2 defaults to 3000 pm.
- Indel designs are refused entirely. synlib250 designs with non-lattice linker jumps are refused entirely. Partial certification of a design whose routing leaves the lattice is out of scope.
- Dual lockfile versions pulled by exact pins of older organs are disclosed, not hidden.

## Named family `[design]`, constants sourced

Family id: `cadnano2-xy+scadnano-spacing-3000pm-v1`

| quantity | value | source |
|---|---|---|
| center spacing | 3000 pm | scadnano `Geometry`: `2 * helix_radius + inter_helix_gap`, defaults 1.0 nm and 1.0 nm `[verified-by-fetch]` |
| radius | 1500 pm | half the named spacing `[design]`, matching cadnano2 formulas that use `radius` with square step `2 * radius` |
| rise | 332 pm | scadnano default `rise_per_base_pair` 0.332 nm `[verified-by-fetch]` |
| twist used only for the dna-snap screw pin | 34300 millidegree | dna-snap 0.1.0 `B_DNA_UNIT_TWIST_MD` `[verified-by-fetch]` |
| honeycomb period | 21 | cadnano2 honeycomb `_step` `[verified-by-fetch]` |
| square period | 32 | cadnano2 square `_step` `[verified-by-fetch]` |

Out of scope families, named and not used: tacoxDNA 2.55/2.60 nm, SAXS spacings, dna-snap fiber rise 3.4 Å, scadnano's commented 2.5 nm SVG spacing.

### Coordinate map `[verified-by-fetch]` cadnano2

Square, both parities:

- `x = col * 3000` pm, exact
- `y = row * 3000` pm, exact

Honeycomb, even parity (`row % 2 == col % 2`):

- `x = col * 1500 * sqrt(3)` pm, outward enclosure
- `y = row * 4500` pm, exact

Honeycomb, odd parity:

- `x = col * 1500 * sqrt(3)` pm, outward enclosure
- `y = row * 4500 + 1500` pm, exact

`sqrt(3)` is enclosed by `interval-core` outward `sqrt` of a scaled integer. cadnano2's float `root3 = 1.732051` is not used. The enclosure width is whatever `interval-core` prints on the first run; it is not guessed here. The planted kill uses a 1000 pm shift, larger than a picometer-scale sqrt enclosure.

`z` of base index `i` is `i * 332` pm.

## Parser

Integer-only JSON. A float literal is refused at the exact field path. An unknown key is refused at the key. Duplicate keys are refused. Leading-zero integers are refused.

Allowed caDNAno v2 keys: `name`, `vstrands`, and the annotation keys observed in the corpus: `oligos`, `sequenceOffset`, `sequence_identity`, `sequence_map`, `sequence_parent_identity`, `topology_first`. Allowed vstrand keys: `num`, `row`, `col`, `scaf`, `stap`, `loop`, `skip`, `stap_colors`, `scafLoop`, `stapLoop`, `scaf_colors`.

`parse` accepts ordinary caDNAno JSON that obeys those field rules and emits canonical bytes. `require_canonical` refuses input whose bytes are not the canonical form and names the field or offset. The non-canonical kill uses `require_canonical`.

scadnano `.sc` and Foldnano `.fn.json` are accepted only as the documented integer fixture subsets shipped with this crate. Real exports of those formats were not in the corpus `[CouldNotLook]`.

## Coverage — refuse, do not silently pass

A design is OutOfScope, and no helix axis is certified, when any of these hold:

- any `loop` value is not 0, or any `skip` value is not 0
- any scaffold or staple link names a helix that is not a cadnano lattice neighbor of the current helix for that helix's parity
- a curved, wireframe, ENSnano, or free helix-path marker is present
- the lattice cannot be named

Honeycomb neighbors, from cadnano2 `getVirtualHelixNeighbors` `[verified-by-fetch]`:

- even parity: `(row, col+1)`, `(row-1, col)`, `(row, col-1)`
- odd parity: `(row, col-1)`, `(row+1, col)`, `(row, col+1)`

Square neighbors: the four axis steps `(row, col±1)` and `(row±1, col)`.

## Deviation

Ideal axis enclosures are re-derived from the named lattice. A claim sidecar states integer picometer coordinates per helix `num`.

For each claimed coordinate, the outward deviation is the distance from the claimed integer to the ideal enclosure. The certificate records the high endpoint of that deviation. The design passes only when every recorded high endpoint is `<= bound_pm`.

Default `bound_pm` is 0. On a square lattice the ideal enclosure is a point, so a claim equal to the re-derived axis has deviation 0 and passes, and a claim shifted by 1000 pm fails. On a honeycomb lattice a claim inside the `x` enclosure has deviation 0 and passes.

No claim sidecar means `IdealOnly`: the ideal is reported, and no deviation pass is issued.

UC3B helix-axis reductions are float simulation output (`quantum` 65535.0) `[measured]`. They are refused as float geometry. They are not compared.

## Crossovers

Crossover endpoints are re-derived from `scaf` and `stap` links whose neighbor helix differs from the current helix. Both ends must name each other. The neighbor must be a lattice neighbor. Preferred plane indices are not checked. On the square lattice, `camel-exact` checks that neighbor center distance squared equals `3000^2`.

## Organs, current crates.io versions verified 2027-01-01 `[measured]`

- dna-snap 0.1.0, checksum `56f813ecf991c490f3e566e167de37037c3e7ed8a6224724455eba84ddd67d64`, rust 1.86
- interval-core 0.1.4, checksum `b29d61e3ca54f62eb12fe8ae507034a8a407eea765af2f256f6c25863abf1d0c`, rust 1.70
- deterministic-transcendental 0.1.2, checksum `a2388b64843db1a56992330349195d73835822c1e8235d750d38a39f910b97c2`, rust 1.86
- camel-exact 0.2.0, checksum `1f8e3ff77b21d751b4833a1ae4822b7e8612292c73ae9120989322fff6a9dd93`, rust 1.70
- receipt-ledger 0.2.2, checksum `c5a22a32533fcb96958226b960b809b3304997acd2144552de3761493121818d`, rust 1.70, published 2027-01-01T05:06:01Z
- manifest-audit-verifier 0.1.1, checksum `e584083d32e05d355f1a49804d19c0487469801e47fe1d407e81ecd499d088be`, rust 1.70
- determinism-cert 0.2.0, checksum `27538e7a49642f46956b86eeb9a3c1f454e4bfadb774f72946364527a202cdc4`, rust 1.75
- honest-core 0.1.4, checksum `dae870630cec2a004cf44874b68c8b16f5c77be88196dc5ed232d645b254ddfe`, rust 1.70

bvh-canon 0.1.1 and polyglot-conformance 0.1.1 are the canonical-parser pattern. They are not dependencies: they read BVH motion and agent state, not origami JSON.

dna-snap 0.1.0 pins interval-core 0.1.3 and honest-core 0.1.2. receipt-ledger 0.2.2 pins honest-core `=0.1.2`. The lockfile may therefore contain those older versions beside the current pins. That dual resolution is disclosed.

MSRV is 1.86, the maximum of the composed organs. `#![forbid(unsafe_code)]`. Zero third-party dependencies. Pins use `=`.

`verify` re-derives the certificate. A stored verdict is checked and never trusted.

## Pre-registered kills

Denominators are the named fixtures in the suite. A kill holds only when every named fixture for that kill behaves as written.

1. **K1 malformed or non-canonical refused at the exact field.** A float literal at `vstrands[0].row` is refused and the refusal names `vstrands[0].row`. A non-canonical but otherwise legal blueprint is refused by `require_canonical`. A missing `vstrands` is refused and the refusal names `vstrands`.
2. **K2 curved or wireframe path refused by the coverage manifest.** A fixture with a curved-path marker is OutOfScope. A fixture whose scaffold link jumps to a non-neighbor helix is OutOfScope. Neither is a silent pass.
3. **K3 planted deviation outside the certified bound fails.** On the square fixture, a claim that shifts one helix axis by 1000 pm, with `bound_pm = 0`, fails. The same fixture with the claim equal to the re-derived axis passes.
4. **K4 re-derivation is byte-stable across two runs.** Two issues of the same input produce identical certificate bytes.
5. **K5 forged stored pass is rejected.** A certificate whose stored verdict says pass, while re-derivation misses the bound, is rejected. This kill was in the bio note and is kept.

## Corpus rules

Zenodo `10.5281/zenodo.25210035`, license MIT. Archives `02_benchmark_designs_120_inputs_and_axes.tar.gz` and `07_synlib250_synthetic_library.tar.gz` matched `SHA256SUMS.txt` `[measured]`.

Scoring, frozen before the score:

- curated denominator 120 caDNAno JSON files under `benchmark-designs/inputs`
- synlib denominator 250 caDNAno JSON files under `synlib250/designs`
- a design counts as certifiable only when parse succeeds, coverage is in scope, and the ideal re-derivation succeeds
- indel refusal and non-neighbor refusal are counted separately and with denominators
- the full archives are not shipped in the crate
- one real clean design is shipped: `108_2022_Edinburgh_Capsule.json`, sha256 `f634a93ea839cf765af777fdf3b86fdbf16d8c389831b62244cd8c17e2d8efa7`, 73690 bytes, square, 12 helices, 192 bases `[measured]`
- authored fixtures are labeled fixtures and are not corpus designs
- if the scratch corpus cannot be read at score time, the full-corpus leg is `[CouldNotLook]`

Scratch inventory before freeze, not a crate result `[measured]`:

- curated120: 120/120 caDNAno v2, 0/120 float literals, 71 honeycomb, 49 square, 64/120 nonzero loop or skip, 53/120 non-neighbor links under the parity neighbor rule, 37/120 clean
- synlib250: 250/250 caDNAno v2, 0/250 float literals, 0/250 indels, 250/250 non-neighbor links

These inventory counts are inputs to the later score. The crate score is printed only after the crate exists. They are not retuned.

## What this certificate does not claim

- It does not claim a folded structure matches a cryo-EM map.
- It does not claim crossover plane-index legality.
- It does not claim scadnano or Foldnano real-export coverage.
- It does not claim the named 3000 pm spacing is a measured helix spacing.
- It does not certify curved helices, wireframe linkers, or designs with insertions or deletions.
