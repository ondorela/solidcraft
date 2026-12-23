//! geom.face_sample, geom.closest_points, geom.mesh and view.overlay on a known cylinder.

use serde_json::Value;
use solidcraft_derive::json;

use crate::Session;

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    match s.execute(id, &p) {
        Ok(v) => v,
        Err(e) => panic!("{id} {p}: {e}"),
    }
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// A radius 10, height 20 cylinder standing on the origin; returns (body, side face name).
fn cylinder(s: &mut Session) -> (String, String) {
    run(s, "solid.cylinder", json!({"radius": 10, "height": 20, "base": [0, 0, 0], "axis": "Z", "body_name": "Cyl"}));
    let faces = run(s, "model.faces", json!({"body": "Cyl"}));
    let side = faces["faces"].as_array().unwrap().iter().find(|x| x["surface_type"] == "cylinder").expect("side face");
    ("Cyl".into(), side["name"].as_str().expect("named").to_string())
}

#[test]
fn face_sample_gives_exact_points_and_outward_normals() {
    let mut s = Session::default();
    let (body, face) = cylinder(&mut s);
    let dom = run(&mut s, "geom.face_sample", json!({"body": body, "face": face, "uv": []}));
    let d = &dom["domain"];
    let (u0, u1, v0, v1) = (f(&d[0][0]), f(&d[0][1]), f(&d[1][0]), f(&d[1][1]));
    let mut uv = Vec::new();
    for i in 0..=4 {
        for j in 0..=4 {
            uv.push([u0 + (u1 - u0) * i as f64 / 4.0, v0 + (v1 - v0) * j as f64 / 4.0]);
        }
    }
    // a point far outside the domain is reported, not invented
    uv.push([u1 + 10.0 * (u1 - u0), v1 + 10.0 * (v1 - v0)]);
    let r = run(&mut s, "geom.face_sample", json!({"body": body, "face": face, "uv": uv}));
    for k in 0..25 {
        let p = &r["points"][k];
        let n = &r["normals"][k];
        let (x, y, z) = (f(&p[0]), f(&p[1]), f(&p[2]));
        assert!(((x * x + y * y).sqrt() - 10.0).abs() < 1e-9, "point {k} on the cylinder: {p}");
        assert!((-1e-9..=20.0 + 1e-9).contains(&z), "point {k} within the height: {p}");
        // outward: along +radial
        let dot = (f(&n[0]) * x + f(&n[1]) * y) / 10.0;
        assert!((dot - 1.0).abs() < 1e-9, "normal {k} outward radial: {n}");
        // interior parameters are on the face; the boundary itself (i or j at 0 or 4) is left open
        let (i, j) = (k / 5, k % 5);
        if (1..4).contains(&i) && (1..4).contains(&j) {
            assert!(r["inside"][k].as_bool().unwrap(), "sample {k} inside the trims");
        }
    }
    assert!(!r["inside"][25].as_bool().unwrap_or(true), "a point beyond the domain is not inside the face");
}

#[test]
fn closest_points_are_exact() {
    let mut s = Session::default();
    let (body, face) = cylinder(&mut s);
    let r = run(&mut s, "geom.closest_points", json!({"body": body, "points": [[25, 0, 5], [0, 3, 30], [3, 4, 10]]}));
    let near = |k: usize, e: [f64; 3], d: f64| {
        let p = &r["points"][k];
        for i in 0..3 {
            assert!((f(&p[i]) - e[i]).abs() < 1e-7, "closest {k}: {p} expected {e:?}");
        }
        assert!((f(&r["distances"][k]) - d).abs() < 1e-7, "distance {k}: {} expected {d}", r["distances"][k]);
        assert!(r["exact"][k].as_bool().unwrap(), "exact {k}");
    };
    near(0, [10.0, 0.0, 5.0], 15.0);
    near(1, [0.0, 3.0, 20.0], 10.0);
    // inside the material, 5 from the side wall: unsigned distance 5
    near(2, [6.0, 8.0, 10.0], 5.0);
    // restricted to the side face, the top-centre point goes to the wall
    let r = run(&mut s, "geom.closest_points", json!({"body": body, "points": [[0, 0, 25]], "faces": [face]}));
    let p = &r["points"][0];
    assert!(((f(&p[0]).powi(2) + f(&p[1]).powi(2)).sqrt() - 10.0).abs() < 1e-7 && (f(&p[2]) - 20.0).abs() < 1e-7, "{p}");
}

#[test]
fn mesh_pages_cover_the_body() {
    let mut s = Session::default();
    let (body, _) = cylinder(&mut s);
    let all = run(&mut s, "geom.mesh", json!({"body": body, "tolerance": 0.01}));
    let total = all["total"].as_u64().unwrap() as usize;
    assert!(total > 50);
    let mut got = 0;
    let mut offset = 0;
    while offset < total {
        let r = run(&mut s, "geom.mesh", json!({"body": body, "tolerance": 0.01, "offset": offset, "limit": 40}));
        let n = r["triangles"].as_array().unwrap().len() / 9;
        assert!(n > 0 && n <= 40);
        for c in r["triangles"].as_array().unwrap().chunks(3) {
            let (x, y, z) = (f(&c[0]), f(&c[1]), f(&c[2]));
            // within the deflection of the exact surfaces
            let rr = (x * x + y * y).sqrt();
            assert!(rr <= 10.0 + 1e-9 && (-1e-9..=20.0 + 1e-9).contains(&z));
            assert!(rr >= 10.0 - 0.01 - 1e-9 || z.abs() < 1e-9 || (z - 20.0).abs() < 1e-9, "vertex off the surface: {x} {y} {z}");
        }
        got += n;
        offset += n;
    }
    assert_eq!(got, total);
    // face names per triangle, and a face filter: the side face's triangles
    // are all on the cylinder, and the faces' totals add up to the body's
    let named = run(&mut s, "geom.mesh", json!({"body": body, "tolerance": 0.01, "limit": 4096, "with_faces": true}));
    let fnames: Vec<String> = named["faces"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(fnames.len(), total.min(4096));
    let mut distinct = fnames.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), 3, "{distinct:?}");
    let mut sum = 0;
    for name in &distinct {
        let r = run(&mut s, "geom.mesh", json!({"body": body, "tolerance": 0.01, "faces": [name]}));
        let n = r["total"].as_u64().unwrap() as usize;
        assert_eq!(n, fnames.iter().filter(|f| *f == name).count());
        let tris = r["triangles"].as_array().unwrap();
        let side = tris.chunks(3).all(|c| ((f(&c[0]).powi(2) + f(&c[1]).powi(2)).sqrt() - 10.0).abs() < 0.011);
        let flat = tris.chunks(3).all(|c| f(&c[2]).abs() < 1e-9 || (f(&c[2]) - 20.0).abs() < 1e-9);
        assert!(side || flat, "face {name}: triangles of more than one face");
        sum += n;
    }
    assert_eq!(sum, total);
}

#[test]
fn overlay_layers_are_owned_and_cleared() {
    let mut s = Session::default();
    let r = run(&mut s, "view.overlay", json!({"layer": "path", "owner": "cam", "polylines": [{"points": [0, 0, 0, 1, 0, 0, 1, 1, 0], "color": [0, 0, 255]}]}));
    assert_eq!(r["vertices"], 3);
    let rev = s.plugin_state.overlay_rev;
    let r = run(&mut s, "view.overlay", json!({"layer": "path", "owner": "cam", "append": true, "polylines": [{"points": [0, 0, 1, 0, 0, 2]}]}));
    assert_eq!((r["polylines"].as_u64(), r["vertices"].as_u64()), (Some(2), Some(5)));
    assert!(s.plugin_state.overlay_rev != rev);
    assert_eq!(s.plugin_state.overlays["cam"]["path"][0].color, [0, 0, 255]);
    // invalid input is refused and changes nothing
    assert!(s.execute("view.overlay", &json!({"layer": "path", "owner": "cam", "polylines": [{"points": [0, 0, 0]}]})).is_err());
    assert!(s.execute("view.overlay", &json!({"layer": "path", "owner": "cam", "polylines": [{"points": [0, 0, 0, 1e300, 0, 0]}]})).is_err());
    assert_eq!(s.plugin_state.overlays["cam"]["path"].len(), 2);
    run(&mut s, "view.overlay", json!({"layer": "*", "owner": "cam", "clear": true}));
    assert!(!s.plugin_state.overlays.contains_key("cam"));
}

/// Translucent triangles and a box to frame (ondorela/solidcraft fork): kept with the layer as
/// filled entries, counted in the vertex budget; whole triangles and a valid box only.
#[test]
fn overlay_triangles_and_a_frame_box() {
    let mut s = Session::default();
    let r = run(&mut s, "view.overlay", json!({"layer": "left", "owner": "cam",
        "polylines": [{"points": [0, 0, 0, 1, 0, 0]}],
        "triangles": [{"points": [0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 1, 0], "color": [255, 0, 0], "alpha": 90, "on_top": true}],
        "frame": [0, 0, -1, 1, 1, 0]}));
    assert_eq!((r["polylines"].as_u64(), r["vertices"].as_u64()), (Some(2), Some(8)));
    let layer = &s.plugin_state.overlays["cam"]["left"];
    assert!(!layer[0].fill && layer[1].fill && layer[1].alpha == 90 && layer[1].on_top && layer[1].color == [255, 0, 0]);
    assert_eq!(layer[1].points.len(), 6);
    assert_eq!(s.plugin_state.overlay_frame, Some(([0.0, 0.0, -1.0], [1.0, 1.0, 0.0])));
    // the defaults: red, alpha 120, depth tested
    run(&mut s, "view.overlay", json!({"layer": "left", "owner": "cam", "append": true, "triangles": [{"points": [0, 0, 0, 1, 0, 0, 1, 1, 0]}]}));
    let t = &s.plugin_state.overlays["cam"]["left"][2];
    assert!(t.fill && t.alpha == 120 && !t.on_top && t.color == [230, 40, 40]);
    // refused, nothing changed: part of a triangle, alpha 0, a box inside out or not finite
    let before = s.plugin_state.overlays.clone();
    for bad in [
        json!({"layer": "left", "owner": "cam", "triangles": [{"points": [0, 0, 0, 1, 0, 0]}]}),
        json!({"layer": "left", "owner": "cam", "triangles": [{"points": []}]}),
        json!({"layer": "left", "owner": "cam", "triangles": [{"points": [0, 0, 0, 1, 0, 0, 1, 1, 0], "alpha": 0}]}),
        json!({"layer": "left", "owner": "cam", "frame": [1, 0, 0, 0, 1, 1]}),
        json!({"layer": "left", "owner": "cam", "frame": [0, 0, 0, 1e300, 1, 1]}),
    ] {
        assert!(s.execute("view.overlay", &bad).is_err(), "{bad}");
    }
    assert_eq!(s.plugin_state.overlays, before);
    // a change without a box keeps none asked anew; clearing keeps the request for the window
    s.plugin_state.overlay_frame = None;
    run(&mut s, "view.overlay", json!({"layer": "left", "owner": "cam", "triangles": [{"points": [0, 0, 0, 1, 0, 0, 1, 1, 0]}]}));
    assert_eq!(s.plugin_state.overlay_frame, None);
    run(&mut s, "view.overlay", json!({"layer": "left", "owner": "cam", "clear": true, "frame": [0, 0, 0, 2, 2, 2]}));
    assert!(!s.plugin_state.overlays.contains_key("cam"));
    assert_eq!(s.plugin_state.overlay_frame, Some(([0.0; 3], [2.0; 3])));
    // 32 layers per owner (the fork; 16 upstream), the 33rd refused
    for k in 0..32 {
        run(&mut s, "view.overlay", json!({"layer": format!("l{k}"), "owner": "cam", "polylines": [{"points": [0, 0, 0, 1, 0, 0]}]}));
    }
    assert!(s.execute("view.overlay", &json!({"layer": "l32", "owner": "cam", "polylines": [{"points": [0, 0, 0, 1, 0, 0]}]})).is_err());
}
