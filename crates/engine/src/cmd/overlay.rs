//! Viewport overlays: polylines a plugin (or a script) draws over the model, such as tool paths,
//! measured deviations or construction guides. View state only: never saved with a design, never
//! an undo step. Inside a plugin run the overlay belongs to that plugin; one plugin cannot change
//! another's layers.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::CommandSpec;
use crate::params::bad;
use crate::plugin::OverlayLine;
use crate::schema::{TypedContract, output_schema_for};
use crate::{Result, Session};

/// Most vertices one owner may keep in all its layers.
pub const MAX_OVERLAY_VERTICES: usize = 4_000_000;
/// Most layers per owner.
pub const MAX_OVERLAY_LAYERS: usize = 16;

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct OverlayPolyline {
    /// Flat world coordinates in mm: x, y, z per vertex (at least two vertices).
    pub points: Vec<f64>,
    /// sRGB colour [r, g, b], 0-255 (default orange).
    #[serde(default)]
    pub color: Option<[u8; 3]>,
    /// Line width in px (0.5 to 8, default 1.5).
    #[serde(default)]
    pub width: Option<f32>,
    /// Draw over the model instead of depth tested (default false).
    #[serde(default)]
    pub on_top: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct OverlayParams {
    /// Layer name (1 to 64 bytes) within the owner.
    pub layer: String,
    /// Polylines of the layer; they replace the layer's content (append: false) or are added to it.
    #[serde(default)]
    pub polylines: Vec<OverlayPolyline>,
    /// Add to the layer instead of replacing it (large layers in several calls).
    #[serde(default)]
    pub append: bool,
    /// Remove the layer (or, with layer "*", all of the owner's layers).
    #[serde(default)]
    pub clear: bool,
    /// Owner of the layer outside a plugin run (scripts); a plugin run always owns its own.
    #[serde(default)]
    pub owner: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct OverlayResult {
    pub owner: String,
    pub layer: String,
    /// Polylines and vertices now in the layer.
    pub polylines: usize,
    pub vertices: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub param_warnings: Vec<String>,
}

pub static COMMANDS: &[CommandSpec] = &[CommandSpec::new("view.overlay", "Viewport Overlay", crate::checked!("view.overlay", overlay))
    .icon("appearance")
    .noundo()
    .read_only()
    .contract(&TypedContract::<OverlayParams>::new())
    .output(output_schema_for::<OverlayResult>)
    .params("layer, polylines?: [{points: flat world-mm x,y,z..., color?: [r,g,b], width?: px, on_top?: bool}], append?: bool, clear?: bool (layer \"*\": all), owner?: id outside a plugin run → draws the polylines over the model in the viewport; view state only (not saved, no undo); a plugin run owns its layers")];

fn overlay(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "view.overlay";
    let args: OverlayParams = serde_json::from_value(p.clone()).map_err(|e| bad(cmd, e.to_string()))?;
    if args.layer.is_empty() || args.layer.len() > 64 {
        return Err(bad(cmd, "`layer` must be 1 to 64 bytes"));
    }
    let owner = match (&s.plugin_state.storage_caller, &s.plugin_state.ui_caller, &args.owner) {
        (Some(c), _, _) => c.id.clone(),
        (None, Some(c), _) => c.clone(),
        (None, None, Some(o)) if craft_plugin::valid_id(o) => o.clone(),
        (None, None, Some(_)) => return Err(bad(cmd, "`owner` must be an id: lowercase letters, digits and dashes")),
        (None, None, None) => "script".to_string(),
    };
    let mut lines = Vec::with_capacity(args.polylines.len());
    for pl in &args.polylines {
        if pl.points.len() % 3 != 0 || pl.points.len() < 6 {
            return Err(bad(cmd, "each polyline needs at least two points as flat x, y, z numbers"));
        }
        if !pl.points.iter().all(|c| c.is_finite() && c.abs() < 1e9) {
            return Err(bad(cmd, "polyline coordinates must be finite"));
        }
        let width = pl.width.unwrap_or(1.5);
        if !(0.5..=8.0).contains(&width) {
            return Err(bad(cmd, "`width` must be 0.5 to 8 px"));
        }
        lines.push(OverlayLine {
            points: pl.points.chunks(3).map(|c| [c[0], c[1], c[2]]).collect(),
            color: pl.color.unwrap_or([255, 140, 0]),
            width,
            on_top: pl.on_top,
        });
    }
    let map = std::sync::Arc::make_mut(&mut s.plugin_state.overlays);
    let layers = map.entry(owner.clone()).or_default();
    if args.clear {
        if args.layer == "*" {
            layers.clear();
        } else {
            layers.remove(&args.layer);
        }
    } else {
        if !layers.contains_key(&args.layer) && layers.len() >= MAX_OVERLAY_LAYERS {
            return Err(bad(cmd, format!("at most {MAX_OVERLAY_LAYERS} overlay layers per owner")));
        }
        let layer = layers.entry(args.layer.clone()).or_default();
        if !args.append {
            layer.clear();
        }
        layer.extend(lines);
        let total: usize = layers.values().flat_map(|l| l.iter()).map(|l| l.points.len()).sum();
        if total > MAX_OVERLAY_VERTICES {
            layers.remove(&args.layer);
            return Err(bad(cmd, format!("over the overlay budget of {MAX_OVERLAY_VERTICES} vertices per owner; the layer was removed")));
        }
    }
    let (polylines, vertices) = layers.get(&args.layer).map_or((0, 0), |l| (l.len(), l.iter().map(|x| x.points.len()).sum()));
    if layers.is_empty() {
        map.remove(&owner);
    }
    s.plugin_state.overlay_rev = s.plugin_state.overlay_rev.wrapping_add(1);
    serde_json::to_value(OverlayResult { owner, layer: args.layer, polylines, vertices, param_warnings: vec![] }).map_err(|e| bad(cmd, e.to_string()))
}
