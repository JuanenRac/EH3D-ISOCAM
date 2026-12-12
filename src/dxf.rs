// =============================================================================
// EH3D-ISOCAM - src/dxf.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The passes as a DXF drawing (the classic ASCII form, polylines in millimetres), one layer for each pass, so that another program can show or edit the paths.

use crate::isolate::Pass;

fn layer_name(k: usize, p: &Pass) -> String {
    if p.rubout {
        format!("RUBOUT_{}", k + 1)
    } else {
        format!("PASS_{}", k + 1)
    }
}

/// The angle of a point round a centre, in degrees from 0 up to (not including) 360.
fn angle_deg(centre: (f64, f64), p: (f64, f64)) -> f64 {
    let a = (p.1 - centre.1).atan2(p.0 - centre.0).to_degrees();
    let a = if a < 0.0 { a + 360.0 } else { a };
    if a >= 360.0 {
        0.0
    } else {
        a
    }
}

/// The passes as DXF text, with the runs of a path that lie on a circle written as arcs (`ARC`) and the rest as straight pieces (`LINE`), as the same fit that makes the arcs
/// of the G-code (`arc_fit_tolerance_mm`; 0 writes exactly what [`write`] writes). A path in which no arc is found is written as one polyline, as [`write`] does. A DXF arc always
/// runs counter-clockwise, so an arc that the tool cuts clockwise is written from its end to its start.
pub fn write_with_arcs(passes: &[Pass], tol_mm: f64) -> Result<String, String> {
    if !crate::arcs::tolerance_ok(tol_mm) {
        return Err(format!(
            "arc_fit_tolerance_mm is {tol_mm}: it must be 0 or from {} to {}",
            crate::arcs::MIN_TOLERANCE_MM,
            crate::arcs::MAX_TOLERANCE_MM
        ));
    }
    if tol_mm == 0.0 {
        return write(passes);
    }
    let mut any = false;
    let mut s = String::from("0\nSECTION\n2\nENTITIES\n");
    for (k, p) in passes.iter().enumerate() {
        let layer = layer_name(k, p);
        for cut in p.cuts() {
            if cut
                .pts
                .iter()
                .any(|q| !(q.0.is_finite() && q.1.is_finite()))
            {
                return Err("a path has a coordinate that is not a number".into());
            }
            any = true;
            let mut pts = cut.pts.clone();
            if cut.closed {
                pts.push(pts[0]);
            }
            let segs = crate::arcs::fit(&pts, tol_mm);
            if crate::arcs::arcs_in(&segs) == 0 {
                s.push_str(&format!(
                    "0\nPOLYLINE\n8\n{layer}\n66\n1\n70\n{}\n",
                    if cut.closed { 1 } else { 0 }
                ));
                for q in &cut.pts {
                    s.push_str(&format!(
                        "0\nVERTEX\n8\n{layer}\n10\n{:.4}\n20\n{:.4}\n30\n0.0\n",
                        q.0, q.1
                    ));
                }
                s.push_str(&format!("0\nSEQEND\n8\n{layer}\n"));
                continue;
            }
            let mut at = pts[0];
            for seg in &segs {
                match *seg {
                    crate::arcs::Seg::Line(to) => {
                        s.push_str(&format!(
                            "0\nLINE\n8\n{layer}\n10\n{:.4}\n20\n{:.4}\n30\n0.0\n11\n{:.4}\n21\n{:.4}\n31\n0.0\n",
                            at.0, at.1, to.0, to.1
                        ));
                    }
                    crate::arcs::Seg::Arc { to, centre, ccw } => {
                        let r = (at.0 - centre.0).hypot(at.1 - centre.1);
                        let (from_deg, to_deg) = if ccw {
                            (angle_deg(centre, at), angle_deg(centre, to))
                        } else {
                            (angle_deg(centre, to), angle_deg(centre, at))
                        };
                        s.push_str(&format!(
                            "0\nARC\n8\n{layer}\n10\n{:.4}\n20\n{:.4}\n30\n0.0\n40\n{r:.4}\n50\n{from_deg:.6}\n51\n{to_deg:.6}\n",
                            centre.0, centre.1
                        ));
                    }
                }
                at = seg.end();
            }
        }
    }
    if !any {
        return Err("there is no path to write".into());
    }
    s.push_str("0\nENDSEC\n0\nEOF\n");
    Ok(s)
}

/// The passes as DXF text. A closed path is a closed polyline, an open run an open one.
pub fn write(passes: &[Pass]) -> Result<String, String> {
    let mut any = false;
    let mut s = String::from("0\nSECTION\n2\nENTITIES\n");
    for (k, p) in passes.iter().enumerate() {
        let layer = layer_name(k, p);
        for cut in p.cuts() {
            if cut
                .pts
                .iter()
                .any(|q| !(q.0.is_finite() && q.1.is_finite()))
            {
                return Err("a path has a coordinate that is not a number".into());
            }
            any = true;
            s.push_str(&format!(
                "0\nPOLYLINE\n8\n{layer}\n66\n1\n70\n{}\n",
                if cut.closed { 1 } else { 0 }
            ));
            for q in &cut.pts {
                s.push_str(&format!(
                    "0\nVERTEX\n8\n{layer}\n10\n{:.4}\n20\n{:.4}\n30\n0.0\n",
                    q.0, q.1
                ));
            }
            s.push_str(&format!("0\nSEQEND\n8\n{layer}\n"));
        }
    }
    if !any {
        return Err("there is no path to write".into());
    }
    s.push_str("0\nENDSEC\n0\nEOF\n");
    Ok(s)
}
