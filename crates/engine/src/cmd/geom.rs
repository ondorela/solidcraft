//! Exact geometry queries for plugins: evaluate a face at (u, v) points, the closest points of a
//! body's faces to given points, and a body's mesh at a chosen chord tolerance in pages. Read-only
//! and generic (a plugin that needs exact surface points, normals, trims and distances: tool
//! paths, inspection, unfolding); every answer is in world millimetres, on the bodies as placed.
//! Batches are sized so a reply stays within the plugin JSON budget (1 MiB).

use cad_values::Vec3;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::CommandSpec;
use crate::params::bad;
use crate::schema::{TypedContract, output_schema_for};
use crate::{Result, Session};

/// Most (u, v) points in one `geom.face_sample` call.
pub const MAX_SAMPLE_POINTS: usize = 4096;
/// Most points in one `geom.closest_points` call.
pub const MAX_CLOSEST_POINTS: usize = 2048;
/// Most triangles in one `geom.mesh` page.
pub const MAX_MESH_PAGE: usize = 4096;

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct FaceSampleParams {
    /// The body's name (as in model.faces).
    pub body: String,
    /// The face, by its persistent name from model.faces.
    pub face: String,
    /// Up to 4096 parameter points [u, v]. Empty: only the face's parameter box.
    #[serde(default)]
    pub uv: Vec<[f64; 2]>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct FaceSampleResult {
    pub body: String,
    pub face: String,
    /// The face's index in model.faces order.
    pub index: usize,
    /// [[u_min, u_max], [v_min, v_max]] of the face.
    pub domain: [[f64; 2]; 2],
    /// Surface points (world mm), one per uv, also outside the trims (the underlying surface);
    /// null where the kernel could not evaluate.
    pub points: Vec<Option<[f64; 3]>>,
    /// Outward unit normals (out of the material), null where undefined.
    pub normals: Vec<Option<[f64; 3]>>,
    /// Whether each (u, v) lies on the trimmed face.
    pub inside: Vec<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub param_warnings: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct ClosestPointsParams {
    /// The body's name.
    pub body: String,
    /// Up to 2048 world points in mm.
    pub points: Vec<[f64; 3]>,
    /// Face names to measure to (default: every face of the body).
    #[serde(default)]
    pub faces: Option<Vec<String>>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ClosestPointsResult {
    pub body: String,
    /// The closest point of the faces to each point (world mm).
    pub points: Vec<[f64; 3]>,
    /// Its distance (unsigned, mm).
    pub distances: Vec<f64>,
    /// Measured on the exact faces (false: the kernel fell back to its mesh for that point).
    pub exact: Vec<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub param_warnings: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct GeomMeshParams {
    /// The body's name.
    pub body: String,
    /// Chord tolerance in mm (finite, at least 0.001).
    pub tolerance: f64,
    /// First triangle of the page (default 0).
    #[serde(default)]
    pub offset: usize,
    /// Triangles in the page (default and most 4096).
    #[serde(default)]
    pub limit: Option<usize>,
    /// Only the triangles of these faces (persistent face names); default all.
    #[serde(default)]
    pub faces: Option<Vec<String>>,
    /// Also return the face name of each triangle of the page.
    #[serde(default)]
    pub with_faces: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct GeomMeshResult {
    pub body: String,
    /// Triangles of the whole mesh.
    pub total: usize,
    pub offset: usize,
    /// Nine numbers per triangle: three corners, world mm, counter-clockwise seen from outside.
    pub triangles: Vec<f64>,
    /// Faces the mesher left out (the rest is meshed).
    pub unmeshed_faces: usize,
    /// With `with_faces`: the face name of each triangle of the page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub param_warnings: Vec<String>,
}

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec::new("geom.face_sample", "Sample Face", crate::checked!("geom.face_sample", face_sample)).icon("inspect").noundo().read_only()
        .contract(&TypedContract::<FaceSampleParams>::new()).output(output_schema_for::<FaceSampleResult>)
        .params("body, face: persistent face name, uv?: up to 4096 [u, v] → domain [[u0,u1],[v0,v1]], points and outward unit normals (world mm, exact surface; null where undefined) and inside (on the trimmed face) per uv; no model changes"),
    CommandSpec::new("geom.closest_points", "Closest Points", crate::checked!("geom.closest_points", closest_points)).icon("inspect").noundo().read_only()
        .contract(&TypedContract::<ClosestPointsParams>::new()).output(output_schema_for::<ClosestPointsResult>)
        .params("body, points: up to 2048 world [x, y, z] in mm, faces?: face names (default all) → points (closest on the exact faces), distances, exact flags; no model changes"),
    CommandSpec::new("geom.mesh", "Body Mesh Page", crate::checked!("geom.mesh", mesh)).icon("inspect").noundo().read_only()
        .contract(&TypedContract::<GeomMeshParams>::new()).output(output_schema_for::<GeomMeshResult>)
        .params("body, tolerance: chord tolerance mm (>= 0.001), offset?, limit?: <= 4096, faces?: face names (only their triangles), with_faces?: bool → world-mm triangles (9 numbers each) of the body's mesh (or of the faces) from offset, and total; with with_faces the face name of each triangle; call again with offset += limit for the rest; no model changes"),
];

fn finite(p: &[f64]) -> bool {
    p.iter().all(|c| c.is_finite() && c.abs() < 1e9)
}

fn face_sample(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "geom.face_sample";
    let args: FaceSampleParams = serde_json::from_value(p.clone()).map_err(|e| bad(cmd, e.to_string()))?;
    if args.uv.len() > MAX_SAMPLE_POINTS {
        return Err(bad(cmd, format!("at most {MAX_SAMPLE_POINTS} uv points per call")));
    }
    if !args.uv.iter().all(|uv| finite(uv)) {
        return Err(bad(cmd, "uv values must be finite"));
    }
    let st = s.world_state()?;
    let b = st.body(&args.body).ok_or_else(|| bad(cmd, format!("no body `{}`", args.body)))?;
    if b.body.is_mesh() {
        return Err(bad(cmd, "exact face sampling requires an exact body; mesh bodies are not supported"));
    }
    let names = solidcraft_doc::naming::face_names(b);
    let index = names.iter().position(|n| *n == args.face).ok_or_else(|| bad(cmd, format!("no face `{}` on `{}`", args.face, b.name)))?;
    let uv = args.uv;
    let out = b
        .body
        .with_trimmed_face(index, |f| {
            let dom = f.uv_bounds();
            let mut points = Vec::with_capacity(uv.len());
            let mut normals = Vec::with_capacity(uv.len());
            let mut inside = Vec::with_capacity(uv.len());
            // spans of the v line at each distinct u (a flow line shares its u)
            let mut last_u: Option<(u64, Option<Vec<[f64; 2]>>)> = None;
            for q in &uv {
                match f.sample(*q) {
                    Some(smp) => {
                        points.push(Some(smp.point));
                        let n = smp.normal;
                        normals.push(if finite(&n) && (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]) > 1e-18 { Some(n) } else { None });
                    }
                    None => {
                        points.push(None);
                        normals.push(None);
                    }
                }
                let key = q[0].to_bits();
                if last_u.as_ref().map_or(true, |(k, _)| *k != key) {
                    last_u = Some((key, f.v_spans(q[0])));
                }
                let spans = last_u.as_ref().and_then(|(_, s)| s.as_ref());
                // the spans hold only within the parameter box (a periodic surface answers for a
                // wrapped u too): a parameter outside the box is not on the face
                let in_box = (0..2).all(|k| {
                    let tol = 1e-9 * (dom[k][1] - dom[k][0]).abs().max(1.0);
                    q[k] >= dom[k][0] - tol && q[k] <= dom[k][1] + tol
                });
                inside.push(in_box && spans.is_some_and(|sp| sp.iter().any(|s| q[1] >= s[0] && q[1] <= s[1])));
            }
            (dom, points, normals, inside)
        })?
        .ok_or_else(|| bad(cmd, format!("the kernel cannot evaluate face `{}`", args.face)))?;
    let (domain, points, normals, inside) = out;
    serde_json::to_value(FaceSampleResult { body: b.name.clone(), face: args.face, index, domain, points, normals, inside, param_warnings: vec![] })
        .map_err(|e| bad(cmd, e.to_string()))
}

fn closest_points(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "geom.closest_points";
    let args: ClosestPointsParams = serde_json::from_value(p.clone()).map_err(|e| bad(cmd, e.to_string()))?;
    if args.points.is_empty() || args.points.len() > MAX_CLOSEST_POINTS {
        return Err(bad(cmd, format!("1 to {MAX_CLOSEST_POINTS} points per call")));
    }
    if !args.points.iter().all(|q| finite(q)) {
        return Err(bad(cmd, "points must be finite"));
    }
    let st = s.world_state()?;
    let b = st.body(&args.body).ok_or_else(|| bad(cmd, format!("no body `{}`", args.body)))?;
    let names = solidcraft_doc::naming::face_names(b);
    let faces: Vec<usize> = match &args.faces {
        None => (0..names.len()).collect(),
        Some(list) => list
            .iter()
            .map(|n| names.iter().position(|x| x == n).ok_or_else(|| bad(cmd, format!("no face `{n}` on `{}`", b.name))))
            .collect::<Result<_>>()?,
    };
    let mut points = Vec::with_capacity(args.points.len());
    let mut distances = Vec::with_capacity(args.points.len());
    let mut exact = Vec::with_capacity(args.points.len());
    for q in &args.points {
        let d = solidcraft_kernel::point_closest(Vec3::new(q[0], q[1], q[2]), &b.body, solidcraft_kernel::Members::Faces(&faces))?
            .ok_or_else(|| bad(cmd, "no closest point (mesh body)"))?;
        points.push([d.to.x, d.to.y, d.to.z]);
        distances.push(d.distance);
        exact.push(d.exact);
    }
    serde_json::to_value(ClosestPointsResult { body: b.name.clone(), points, distances, exact, param_warnings: vec![] }).map_err(|e| bad(cmd, e.to_string()))
}

fn mesh(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "geom.mesh";
    let args: GeomMeshParams = serde_json::from_value(p.clone()).map_err(|e| bad(cmd, e.to_string()))?;
    if !args.tolerance.is_finite() || args.tolerance < 1e-3 {
        return Err(bad(cmd, "tolerance must be finite and at least 0.001 mm"));
    }
    let limit = args.limit.unwrap_or(MAX_MESH_PAGE).clamp(1, MAX_MESH_PAGE);
    let st = s.world_state()?;
    let b = st.body(&args.body).ok_or_else(|| bad(cmd, format!("no body `{}`", args.body)))?;
    let m = b.body.mesh(&solidcraft_kernel::MeshTolerance::chord(args.tolerance))?;
    let names = solidcraft_doc::naming::face_names(b);
    let wanted: Option<Vec<usize>> = match &args.faces {
        None => None,
        Some(fs) => Some(
            fs.iter()
                .map(|f| names.iter().position(|n| n == f).ok_or_else(|| bad(cmd, format!("no face `{f}` on `{}`", b.name))))
                .collect::<Result<Vec<_>>>()?,
        ),
    };
    if (wanted.is_some() || args.with_faces) && m.tri_face.len() != m.triangles.len() {
        return Err(bad(cmd, "this body's mesh does not record the face of each triangle"));
    }
    // triangles of the selected faces, in mesh order
    let picked: Vec<usize> = match &wanted {
        None => (0..m.triangles.len()).collect(),
        Some(w) => (0..m.triangles.len()).filter(|&i| w.contains(&(m.tri_face[i] as usize))).collect(),
    };
    let total = picked.len();
    let end = (args.offset + limit).min(total);
    let mut triangles = Vec::with_capacity(9 * end.saturating_sub(args.offset));
    let mut faces = Vec::new();
    for &ti in picked.get(args.offset..end).unwrap_or(&[]) {
        for &i in &m.triangles[ti] {
            let v = m.positions.get(i as usize).ok_or_else(|| bad(cmd, "mesh triangle names a vertex it does not have"))?;
            triangles.extend([v.x, v.y, v.z]);
        }
        if args.with_faces {
            faces.push(names.get(m.tri_face[ti] as usize).cloned().unwrap_or_default());
        }
    }
    let unmeshed_faces = b.body.unmeshed_faces();
    serde_json::to_value(GeomMeshResult { body: b.name.clone(), total, offset: args.offset, triangles, unmeshed_faces, faces, param_warnings: vec![] })
        .map_err(|e| bad(cmd, e.to_string()))
}
