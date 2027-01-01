//! Strict readers for caDNAno v2 and the two fixture subsets.

use crate::json::{canonical_bytes, parse_json, Json, JsonError};
use crate::lattice::hex32;
use crate::model::{Blueprint, HelixRec, Lattice, Refusal};

const TOP_KEYS: &[&str] = &[
    "name",
    "vstrands",
    "oligos",
    "sequenceOffset",
    "sequence_identity",
    "sequence_map",
    "sequence_parent_identity",
    "topology_first",
    "path",
    "geometry",
    "curved",
    "wireframe",
];

const VSTRAND_KEYS: &[&str] = &[
    "num",
    "row",
    "col",
    "scaf",
    "stap",
    "loop",
    "skip",
    "stap_colors",
    "scafLoop",
    "stapLoop",
    "scaf_colors",
];

/// Parse a blueprint. Floats and unknown keys are refused at the field.
pub fn parse_blueprint(bytes: &[u8]) -> Result<Blueprint, Refusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| Refusal::at("$", "input is not UTF-8"))?;
    let json = parse_json(text).map_err(from_json)?;
    if json.get("vstrands").is_some() {
        parse_cadnano(&json)
    } else if json.get("origami_deviation_subset").is_some() {
        parse_subset(&json)
    } else {
        Err(Refusal::at(
            "vstrands",
            "input is not a caDNAno v2 blueprint or a named fixture subset",
        ))
    }
}

/// Refuse input whose bytes are not the canonical form.
pub fn require_canonical(bytes: &[u8]) -> Result<Blueprint, Refusal> {
    let bp = parse_blueprint(bytes)?;
    let text = std::str::from_utf8(bytes).map_err(|_| Refusal::at("$", "input is not UTF-8"))?;
    let json = parse_json(text).map_err(from_json)?;
    let canon = canonical_bytes(&json);
    if canon != bytes {
        let field = first_diff_field(bytes, &canon);
        return Err(Refusal::at(field, "non-canonical blueprint refused"));
    }
    Ok(bp)
}

/// Canonical bytes of a parsed input document.
pub fn canonical_document(bytes: &[u8]) -> Result<Vec<u8>, Refusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| Refusal::at("$", "input is not UTF-8"))?;
    let json = parse_json(text).map_err(from_json)?;
    Ok(canonical_bytes(&json))
}

/// Coverage check. A refused design is not certified.
pub fn coverage(bp: &Blueprint) -> Result<(), Refusal> {
    if let Some(marker) = bp.markers.first() {
        return Err(Refusal::at(
            marker,
            "curved or wireframe path refused by the coverage manifest",
        ));
    }
    for helix in &bp.helices {
        for (i, loop_len) in helix.loops.iter().enumerate() {
            if *loop_len != 0 {
                return Err(Refusal::at(
                    format!("vstrand.{}.loop[{i}]", helix.num),
                    "insertion is out of scope",
                ));
            }
        }
        for (i, skip) in helix.skips.iter().enumerate() {
            if *skip != 0 {
                return Err(Refusal::at(
                    format!("vstrand.{}.skip[{i}]", helix.num),
                    "deletion is out of scope",
                ));
            }
        }
        check_links(bp, helix, "scaf", &helix.scaf)?;
        check_links(bp, helix, "stap", &helix.stap)?;
    }
    Ok(())
}

fn check_links(
    bp: &Blueprint,
    helix: &HelixRec,
    strand: &str,
    cells: &[[i32; 4]],
) -> Result<(), Refusal> {
    for (index, cell) in cells.iter().enumerate() {
        for nh in [cell[0], cell[2]] {
            if nh < 0 || nh == helix.num {
                continue;
            }
            let neighbor = bp.helices.iter().find(|h| h.num == nh).ok_or_else(|| {
                Refusal::at(
                    format!("vstrand.{}.{strand}[{index}]", helix.num),
                    "neighbor helix missing",
                )
            })?;
            let allowed = crate::lattice::neighbors(bp.lattice, helix.row, helix.col);
            if !allowed
                .iter()
                .any(|&(r, c)| r == neighbor.row && c == neighbor.col)
            {
                return Err(Refusal::at(
                    format!("vstrand.{}.{strand}[{index}]", helix.num),
                    "wireframe or linker jump refused by the coverage manifest",
                ));
            }
        }
    }
    Ok(())
}

fn parse_cadnano(json: &Json) -> Result<Blueprint, Refusal> {
    let fields = json
        .as_obj()
        .ok_or_else(|| Refusal::at("$", "blueprint must be an object"))?;
    let mut markers = Vec::new();
    for (key, value) in fields {
        if !TOP_KEYS.contains(&key.as_str()) {
            return Err(Refusal::at(key, "unknown key refused"));
        }
        if matches!(key.as_str(), "path" | "geometry" | "curved" | "wireframe") {
            markers.push(key.clone());
        }
        if let Some(s) = value.as_str() {
            let lower = s.to_ascii_lowercase();
            if lower.contains("curved") || lower.contains("wireframe") || lower.contains("ensnano")
            {
                markers.push(key.clone());
            }
        }
    }
    let name = match json.get("name") {
        Some(Json::Str(s)) => s.clone(),
        Some(_) => return Err(Refusal::at("name", "name must be a string")),
        None => String::new(),
    };
    let strands = json
        .get("vstrands")
        .and_then(Json::as_arr)
        .ok_or_else(|| Refusal::at("vstrands", "vstrands must be an array"))?;
    if strands.is_empty() {
        return Err(Refusal::at("vstrands", "vstrands is empty"));
    }
    let mut helices = Vec::with_capacity(strands.len());
    let mut num_bases = None;
    for (i, strand) in strands.iter().enumerate() {
        let helix = parse_vstrand(strand, i)?;
        match num_bases {
            None => num_bases = Some(helix.scaf.len()),
            Some(n) if n != helix.scaf.len() => {
                return Err(Refusal::at(
                    format!("vstrands[{i}].scaf"),
                    "helix length differs from vstrands[0].scaf",
                ));
            }
            Some(_) => {}
        }
        if helices.iter().any(|h: &HelixRec| h.num == helix.num) {
            return Err(Refusal::at(
                format!("vstrands[{i}].num"),
                "duplicate helix number",
            ));
        }
        helices.push(helix);
    }
    helices.sort_by_key(|h| h.num);
    let num_bases = num_bases.unwrap_or(0);
    let lattice = infer_lattice(num_bases)?;
    Ok(Blueprint {
        format: "cadnano-v2",
        name,
        lattice,
        num_bases,
        helices,
        markers,
    })
}

fn parse_vstrand(strand: &Json, i: usize) -> Result<HelixRec, Refusal> {
    let fields = strand
        .as_obj()
        .ok_or_else(|| Refusal::at(format!("vstrands[{i}]"), "vstrand must be an object"))?;
    for (key, _) in fields {
        if !VSTRAND_KEYS.contains(&key.as_str()) {
            return Err(Refusal::at(
                format!("vstrands[{i}].{key}"),
                "unknown key refused",
            ));
        }
    }
    let num = req_i32(strand, &format!("vstrands[{i}]"), "num")?;
    let row = req_i32(strand, &format!("vstrands[{i}]"), "row")?;
    let col = req_i32(strand, &format!("vstrands[{i}]"), "col")?;
    let scaf = req_links(strand, &format!("vstrands[{i}]"), "scaf")?;
    let stap = req_links(strand, &format!("vstrands[{i}]"), "stap")?;
    let loops = req_int_list(strand, &format!("vstrands[{i}]"), "loop")?;
    let skips = req_int_list(strand, &format!("vstrands[{i}]"), "skip")?;
    let n = scaf.len();
    if stap.len() != n {
        return Err(Refusal::at(
            format!("vstrands[{i}].stap"),
            "stap length differs from scaf",
        ));
    }
    if loops.len() != n {
        return Err(Refusal::at(
            format!("vstrands[{i}].loop"),
            "loop length differs from scaf",
        ));
    }
    if skips.len() != n {
        return Err(Refusal::at(
            format!("vstrands[{i}].skip"),
            "skip length differs from scaf",
        ));
    }
    Ok(HelixRec {
        num,
        row,
        col,
        scaf,
        stap,
        loops,
        skips,
    })
}

fn parse_subset(json: &Json) -> Result<Blueprint, Refusal> {
    let kind = json
        .get("origami_deviation_subset")
        .and_then(Json::as_str)
        .ok_or_else(|| Refusal::at("origami_deviation_subset", "subset id must be a string"))?;
    let format = match kind {
        "scadnano-lattice-v1" => "scadnano-lattice-v1",
        "foldnano-lattice-v1" => "foldnano-lattice-v1",
        _ => {
            return Err(Refusal::at(
                "origami_deviation_subset",
                "unknown fixture subset",
            ))
        }
    };
    let grid = json
        .get("grid")
        .and_then(Json::as_str)
        .ok_or_else(|| Refusal::at("grid", "grid must be a string"))?;
    let lattice = match grid {
        "square" => Lattice::Square,
        "honeycomb" => Lattice::Honeycomb,
        _ => return Err(Refusal::at("grid", "grid must be square or honeycomb")),
    };
    let name = json
        .get("name")
        .and_then(Json::as_str)
        .unwrap_or("")
        .to_string();
    let helices_json = json
        .get("helices")
        .and_then(Json::as_arr)
        .ok_or_else(|| Refusal::at("helices", "helices must be an array"))?;
    if helices_json.is_empty() {
        return Err(Refusal::at("helices", "helices is empty"));
    }
    let mut helices = Vec::new();
    let mut num_bases = None;
    for (i, item) in helices_json.iter().enumerate() {
        let num = req_i32(item, &format!("helices[{i}]"), "num")?;
        let row = req_i32(item, &format!("helices[{i}]"), "row")?;
        let col = req_i32(item, &format!("helices[{i}]"), "col")?;
        let bases = req_i32(item, &format!("helices[{i}]"), "bases")?;
        if bases <= 0 {
            return Err(Refusal::at(
                format!("helices[{i}].bases"),
                "bases must be positive",
            ));
        }
        let bases = bases as usize;
        match num_bases {
            None => num_bases = Some(bases),
            Some(n) if n != bases => {
                return Err(Refusal::at(
                    format!("helices[{i}].bases"),
                    "helix length differs",
                ))
            }
            Some(_) => {}
        }
        let empty = vec![[-1, -1, -1, -1]; bases];
        helices.push(HelixRec {
            num,
            row,
            col,
            scaf: empty.clone(),
            stap: empty,
            loops: vec![0; bases],
            skips: vec![0; bases],
        });
    }
    let num_bases = num_bases.unwrap_or(0);
    match lattice {
        Lattice::Square if num_bases % 32 != 0 => {
            return Err(Refusal::at(
                "helices[0].bases",
                "square subset length is not a multiple of 32",
            ))
        }
        Lattice::Honeycomb if num_bases % 21 != 0 => {
            return Err(Refusal::at(
                "helices[0].bases",
                "honeycomb subset length is not a multiple of 21",
            ))
        }
        _ => {}
    }
    if let Some(links) = json.get("crossovers").and_then(Json::as_arr) {
        for (i, link) in links.iter().enumerate() {
            let cells = link.as_arr().ok_or_else(|| {
                Refusal::at(format!("crossovers[{i}]"), "crossover must be an array")
            })?;
            if cells.len() != 4 {
                return Err(Refusal::at(
                    format!("crossovers[{i}]"),
                    "crossover must have four integers",
                ));
            }
            let mut vals = [0i32; 4];
            for (k, cell) in cells.iter().enumerate() {
                vals[k] = cell
                    .as_int()
                    .and_then(|v| i32::try_from(v).ok())
                    .ok_or_else(|| {
                        Refusal::at(
                            format!("crossovers[{i}][{k}]"),
                            "crossover field must be an integer",
                        )
                    })?;
            }
            let (h, idx, nh, nidx) = (vals[0], vals[1], vals[2], vals[3]);
            apply_link(&mut helices, h, idx, nh, nidx, i)?;
            apply_link(&mut helices, nh, nidx, h, idx, i)?;
        }
    }
    let mut markers = Vec::new();
    if let Some(path) = json.get("path").and_then(Json::as_str) {
        let lower = path.to_ascii_lowercase();
        if lower.contains("curved") || lower.contains("wireframe") {
            markers.push("path".to_string());
        }
    }
    helices.sort_by_key(|h| h.num);
    Ok(Blueprint {
        format,
        name,
        lattice,
        num_bases,
        helices,
        markers,
    })
}

fn apply_link(
    helices: &mut [HelixRec],
    helix: i32,
    index: i32,
    neighbor: i32,
    neighbor_index: i32,
    link_i: usize,
) -> Result<(), Refusal> {
    let rec = helices
        .iter_mut()
        .find(|h| h.num == helix)
        .ok_or_else(|| Refusal::at(format!("crossovers[{link_i}]"), "crossover helix missing"))?;
    if index < 0 || index as usize >= rec.scaf.len() {
        return Err(Refusal::at(
            format!("crossovers[{link_i}]"),
            "crossover index out of range",
        ));
    }
    let cell = &mut rec.scaf[index as usize];
    cell[2] = neighbor;
    cell[3] = neighbor_index;
    if cell[0] < 0 {
        cell[0] = helix;
        cell[1] = index;
    }
    Ok(())
}

fn infer_lattice(num_bases: usize) -> Result<Lattice, Refusal> {
    if num_bases == 0 {
        return Err(Refusal::at("vstrands[0].scaf", "scaf is empty"));
    }
    if num_bases % 32 == 0 {
        Ok(Lattice::Square)
    } else if num_bases % 21 == 0 {
        Ok(Lattice::Honeycomb)
    } else {
        Err(Refusal::at(
            "vstrands[0].scaf",
            "length names neither the square nor the honeycomb lattice",
        ))
    }
}

fn req_i32(obj: &Json, path: &str, key: &str) -> Result<i32, Refusal> {
    let field = format!("{path}.{key}");
    let value = obj
        .get(key)
        .ok_or_else(|| Refusal::at(&field, "required integer missing"))?;
    let int = value
        .as_int()
        .ok_or_else(|| Refusal::at(&field, "field must be an integer"))?;
    i32::try_from(int).map_err(|_| Refusal::at(field, "integer out of range"))
}

fn req_links(obj: &Json, path: &str, key: &str) -> Result<Vec<[i32; 4]>, Refusal> {
    let field = format!("{path}.{key}");
    let items = obj
        .get(key)
        .and_then(Json::as_arr)
        .ok_or_else(|| Refusal::at(&field, "field must be an array"))?;
    let mut out = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let cells = item.as_arr().ok_or_else(|| {
            Refusal::at(
                format!("{field}[{i}]"),
                "link must be an array of four integers",
            )
        })?;
        if cells.len() != 4 {
            return Err(Refusal::at(
                format!("{field}[{i}]"),
                "link must be an array of four integers",
            ));
        }
        let mut link = [0i32; 4];
        for (k, cell) in cells.iter().enumerate() {
            let int = cell.as_int().ok_or_else(|| {
                Refusal::at(
                    format!("{field}[{i}][{k}]"),
                    "link field must be an integer",
                )
            })?;
            link[k] = i32::try_from(int)
                .map_err(|_| Refusal::at(format!("{field}[{i}][{k}]"), "integer out of range"))?;
        }
        out.push(link);
    }
    Ok(out)
}

fn req_int_list(obj: &Json, path: &str, key: &str) -> Result<Vec<i32>, Refusal> {
    let field = format!("{path}.{key}");
    let items = obj
        .get(key)
        .and_then(Json::as_arr)
        .ok_or_else(|| Refusal::at(&field, "field must be an array"))?;
    let mut out = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let int = item
            .as_int()
            .ok_or_else(|| Refusal::at(format!("{field}[{i}]"), "field must be an integer"))?;
        out.push(
            i32::try_from(int)
                .map_err(|_| Refusal::at(format!("{field}[{i}]"), "integer out of range"))?,
        );
    }
    Ok(out)
}

fn from_json(err: JsonError) -> Refusal {
    Refusal::at(err.field, err.message)
}

fn first_diff_field(input: &[u8], canon: &[u8]) -> String {
    let n = input.len().min(canon.len());
    let mut i = 0;
    while i < n && input[i] == canon[i] {
        i += 1;
    }
    format!("byte[{i}]")
}

/// Digest of canonical blueprint bytes.
pub fn blueprint_digest_hex(bytes: &[u8]) -> Result<String, Refusal> {
    let canon = canonical_document(bytes)?;
    Ok(hex32(&crate::lattice::sha256(&canon)))
}
