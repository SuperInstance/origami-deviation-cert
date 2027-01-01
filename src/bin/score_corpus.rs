//! Score a directory of caDNAno JSON blueprints. Prints denominators.

use origami_deviation_cert::lattice::neighbors;
use origami_deviation_cert::{issue, parse_blueprint, Blueprint};
use std::env;
use std::fs;

fn flags(bp: &Blueprint) -> (bool, bool) {
    let indel = bp
        .helices
        .iter()
        .any(|h| h.loops.iter().any(|v| *v != 0) || h.skips.iter().any(|v| *v != 0));
    let nonneighbor = bp.helices.iter().any(|helix| {
        let allowed = neighbors(bp.lattice, helix.row, helix.col);
        helix.scaf.iter().chain(helix.stap.iter()).any(|cell| {
            [cell[0], cell[2]].iter().any(|nh| {
                if *nh < 0 || *nh == helix.num {
                    return false;
                }
                match bp.helices.iter().find(|h| h.num == *nh) {
                    None => true,
                    Some(other) => !allowed
                        .iter()
                        .any(|&(r, c)| r == other.row && c == other.col),
                }
            })
        })
    });
    (indel, nonneighbor)
}

fn main() {
    let mut args = env::args().skip(1);
    let dir = args.next().expect("usage: score_corpus DIR");
    let label = args.next().unwrap_or_else(|| dir.clone());
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("read {dir}: {e}"))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();
    paths.sort();
    let n = paths.len();
    let mut certifiable = 0usize;
    let mut parse_refused = 0usize;
    let mut indel_first = 0usize;
    let mut wire_first = 0usize;
    let mut other = 0usize;
    let mut any_indel = 0usize;
    let mut any_nonneighbor = 0usize;
    let mut both = 0usize;
    for path in &paths {
        let bytes = fs::read(path).unwrap();
        if let Ok(bp) = parse_blueprint(&bytes) {
            let (indel, nonneighbor) = flags(&bp);
            if indel {
                any_indel += 1;
            }
            if nonneighbor {
                any_nonneighbor += 1;
            }
            if indel && nonneighbor {
                both += 1;
            }
        }
        match issue(&bytes, None) {
            Ok(cert) if cert.verdict == "IdealOnly" => certifiable += 1,
            Ok(_) => other += 1,
            Err(err) => {
                if err.reason.contains("insertion") || err.reason.contains("deletion") {
                    indel_first += 1;
                } else if err.reason.contains("wireframe") || err.reason.contains("coverage") {
                    wire_first += 1;
                } else {
                    parse_refused += 1;
                    eprintln!(
                        "REFUSED {} field={} reason={}",
                        path.file_name().and_then(|s| s.to_str()).unwrap_or("?"),
                        err.field,
                        err.reason
                    );
                }
            }
        }
    }
    println!("corpus {label}");
    println!("designs {n}");
    println!("certifiable {certifiable}/{n}");
    println!("indel_first_refusal {indel_first}/{n}");
    println!("wireframe_or_coverage_first_refusal {wire_first}/{n}");
    println!("designs_with_indel {any_indel}/{n}");
    println!("designs_with_nonneighbor_link {any_nonneighbor}/{n}");
    println!("designs_with_both_indel_and_nonneighbor {both}/{n}");
    println!("parse_refused {parse_refused}/{n}");
    println!("other {other}/{n}");
}
