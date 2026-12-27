use crate::kle::{KleKey, KleLayout};
use serde_json::{Value, json};

#[derive(Debug, Clone)]
pub struct ImportOptions {
    pub switch_type: String,
    pub plate_thickness: f64,
    pub margin: f64,
    pub corner_radius: f64,
    pub stabilizers: String,
    pub cutout_tolerance: f64,
    pub mounting_holes: String,
    pub origin: String,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            switch_type: "mx".to_string(),
            plate_thickness: 1.5,
            margin: 6.0,
            corner_radius: 3.0,
            stabilizers: "cherry-pcb".to_string(),
            cutout_tolerance: 0.0,
            mounting_holes: "m3".to_string(),
            origin: "center".to_string(),
        }
    }
}

impl ImportOptions {
    pub fn from_json(v: &Value) -> Self {
        let mut o = Self::default();
        if let Some(s) = v.get("switch_type").and_then(Value::as_str) {
            o.switch_type = s.to_string();
        }
        if let Some(n) = v.get("plate_thickness").and_then(Value::as_f64) {
            o.plate_thickness = n.clamp(0.8, 6.0);
        }
        if let Some(n) = v.get("margin").and_then(Value::as_f64) {
            o.margin = n.clamp(2.0, 30.0);
        }
        if let Some(n) = v.get("corner_radius").and_then(Value::as_f64) {
            o.corner_radius = n.clamp(0.0, 15.0);
        }
        if let Some(s) = v.get("stabilizers").and_then(Value::as_str) {
            o.stabilizers = s.to_string();
        }
        if let Some(n) = v.get("cutout_tolerance").and_then(Value::as_f64) {
            o.cutout_tolerance = n.clamp(-0.3, 0.5);
        }
        if let Some(s) = v.get("mounting_holes").and_then(Value::as_str) {
            o.mounting_holes = s.to_string();
        }
        if let Some(s) = v.get("origin").and_then(Value::as_str) {
            o.origin = s.to_string();
        }
        o
    }
}

fn round6(v: f64) -> f64 {
    (v * 1_000_000.0).round() / 1_000_000.0
}

fn fmt(v: f64) -> String {
    format!("{}", round6(v))
}

fn build_plate_sketch(w: f64, h: f64, r: f64, ox: f64, oy: f64) -> Value {
    let x0 = ox;
    let y0 = oy;
    let x1 = ox + w;
    let y1 = oy + h;
    let r = r.min(w * 0.45).min(h * 0.45);

    let mut points = vec![json!({"id": "origin", "pos": [0.0, 0.0], "fixed": true})];
    let mut curves = Vec::new();

    if r <= 1e-4 {
        let p1 = 1usize;
        let p2 = 2usize;
        let p3 = 3usize;
        let p4 = 4usize;
        points.push(json!({"id": "p1", "pos": [round6(x0), round6(y0)], "fixed": false}));
        points.push(json!({"id": "p2", "pos": [round6(x1), round6(y0)], "fixed": false}));
        points.push(json!({"id": "p3", "pos": [round6(x1), round6(y1)], "fixed": false}));
        points.push(json!({"id": "p4", "pos": [round6(x0), round6(y1)], "fixed": false}));
        curves.push(json!({"id": "l1", "type": "line", "a": p1, "b": p2, "construction": false}));
        curves.push(json!({"id": "l2", "type": "line", "a": p2, "b": p3, "construction": false}));
        curves.push(json!({"id": "l3", "type": "line", "a": p3, "b": p4, "construction": false}));
        curves.push(json!({"id": "l4", "type": "line", "a": p4, "b": p1, "construction": false}));
    } else {
        // Counter-clockwise rounded rectangle starting bottom edge
        let coords = [
            ("c_bl", [x0 + r, y0 + r]), // 1
            ("c_br", [x1 - r, y0 + r]), // 2
            ("c_tr", [x1 - r, y1 - r]), // 3
            ("c_tl", [x0 + r, y1 - r]), // 4
            ("p1", [x0 + r, y0]),       // 5
            ("p2", [x1 - r, y0]),       // 6
            ("p3", [x1, y0 + r]),       // 7
            ("p4", [x1, y1 - r]),       // 8
            ("p5", [x1 - r, y1]),       // 9
            ("p6", [x0 + r, y1]),       // 10
            ("p7", [x0, y1 - r]),       // 11
            ("p8", [x0, y0 + r]),       // 12
        ];
        for (id, pos) in coords {
            points.push(json!({"id": id, "pos": [round6(pos[0]), round6(pos[1])], "fixed": false}));
        }
        curves.push(json!({"id": "l1", "type": "line", "a": 5, "b": 6, "construction": false}));
        curves.push(json!({"id": "a1", "type": "arc", "c": 2, "a": 6, "b": 7, "construction": false}));
        curves.push(json!({"id": "l2", "type": "line", "a": 7, "b": 8, "construction": false}));
        curves.push(json!({"id": "a2", "type": "arc", "c": 3, "a": 8, "b": 9, "construction": false}));
        curves.push(json!({"id": "l3", "type": "line", "a": 9, "b": 10, "construction": false}));
        curves.push(json!({"id": "a3", "type": "arc", "c": 4, "a": 10, "b": 11, "construction": false}));
        curves.push(json!({"id": "l4", "type": "line", "a": 11, "b": 12, "construction": false}));
        curves.push(json!({"id": "a4", "type": "arc", "c": 1, "a": 12, "b": 5, "construction": false}));
    }

    json!({
        "points": points,
        "curves": curves,
        "constraints": [],
        "counters": {"line": 4, "arc": 4, "circle": 0}
    })
}

fn push_rect_cut(
    features: &mut Vec<Value>,
    next_id: &mut u64,
    label: &str,
    center: [f64; 2],
    size: [f64; 2],
    rot_deg: f64,
    plate_thickness: f64,
) {
    let [cx, cy] = center;
    let [rw, rh] = size;
    let z0 = -0.5;
    let cut_h = plate_thickness + 1.0;

    if rot_deg.abs() < 1e-4 {
        let fid = *next_id;
        *next_id += 1;
        features.push(json!({
            "id": fid,
            "name": label,
            "suppressed": false,
            "type": "box",
            "corner": [round6(cx - rw * 0.5), round6(cy - rh * 0.5), z0],
            "length": fmt(rw),
            "width": fmt(rh),
            "height": fmt(cut_h),
            "operation": "cut",
            "participants": ["Plate"],
            "name_kept_by": []
        }));
    } else {
        let hw = rw * 0.5;
        let hh = rh * 0.5;
        let corners = [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]];
        push_outline_cut(features, next_id, label, center, &corners, rot_deg, plate_thickness);
    }
}

/// Cuts the closed outline `corners`, given around `center` and turned by `rot_deg`.
fn push_outline_cut(
    features: &mut Vec<Value>,
    next_id: &mut u64,
    label: &str,
    center: [f64; 2],
    corners: &[[f64; 2]],
    rot_deg: f64,
    plate_thickness: f64,
) {
    let [cx, cy] = center;
    let (sin, cos) = rot_deg.to_radians().sin_cos();
    let count = corners.len();
    let mut pts = vec![json!({"id": "origin", "pos": [0.0, 0.0], "fixed": true})];
    let mut curves = Vec::with_capacity(count);
    for (i, [lx, ly]) in corners.iter().enumerate() {
        let x = cx + lx * cos - ly * sin;
        let y = cy + lx * sin + ly * cos;
        pts.push(json!({"id": format!("p{}", i + 1), "pos": [round6(x), round6(y)], "fixed": false}));
        curves.push(json!({
            "id": format!("l{}", i + 1), "type": "line", "a": i + 1, "b": (i + 1) % count + 1, "construction": false
        }));
    }
    let sk_id = *next_id;
    let ex_id = sk_id + 1;
    *next_id += 2;
    features.push(json!({
        "id": sk_id,
        "name": format!("{label}_sketch"),
        "suppressed": false,
        "type": "sketch",
        "plane": {"type": "origin", "name": "XY"},
        "sketch": {
            "points": pts, "curves": curves, "constraints": [],
            "counters": {"line": count, "arc": 0, "circle": 0}
        }
    }));
    features.push(json!({
        "id": ex_id,
        "name": label,
        "suppressed": false,
        "type": "extrude",
        "sketch": sk_id,
        "profiles": {"type": "drawn_material"},
        "extent": {"distance": fmt(plate_thickness + 1.0), "convention": "total_distance", "direction": "positive"},
        "operation": "cut",
        "participants": ["Plate"],
        "name_kept_by": []
    }));
}

/// The cutout for a Cherry stabilizer around the middle of its key, with `y` away from the typist.
///
/// The sizes are those of "Metal Frame Cutout Dimensions" in Cherry's MX Series datasheet, page
/// 10-4 (https://media.digikey.com/pdf/Data%20Sheets/Cherry%20PDFs/MX%20Series.pdf), in inches. A
/// housing's slot sits around each stem, and a channel for the wire joins the two slots through
/// the switch cutout. `grow` is the clearance on every side.
fn cherry_outline(stem: f64, grow: f64) -> Vec<[f64; 2]> {
    const INCH: f64 = 25.4;
    let out = |inches: f64| inches * INCH + grow;
    let half = out(0.262 / 2.0);
    let (top, bottom) = (out(0.484 - 0.26), -out(0.26));
    let (tab, tab_bottom) = (out(0.12 / 2.0), -out(0.53 - 0.484 + 0.26));
    let (notch, notch_top, notch_bottom) = (out(0.165), out(0.11 - 0.02), -out(0.02));
    let (wire_top, wire_bottom) = if stem < 15.0 {
        (out(0.484 - 0.26 - 0.032), -out(0.26 - 0.031))
    } else {
        // Drawn without a dimension: about a third of the slot's height, in the middle.
        (2.3 + grow, -2.3 - grow)
    };
    let right = [
        [stem - half, wire_bottom],
        [stem - half, bottom],
        [stem - tab, bottom],
        [stem - tab, tab_bottom],
        [stem + tab, tab_bottom],
        [stem + tab, bottom],
        [stem + half, bottom],
        [stem + half, notch_bottom],
        [stem + notch, notch_bottom],
        [stem + notch, notch_top],
        [stem + half, notch_top],
        [stem + half, top],
        [stem - half, top],
        [stem - half, wire_top],
    ];
    let left = right.iter().rev().map(|[x, y]| [-x, *y]);
    right.iter().copied().chain(left).collect()
}

/// How far each stabilizer stem sits from the middle of the key, by the key's length in units.
/// Source: https://deskthority.net/wiki/Space_bar_dimensions; for 6U the symmetric variant.
const STEM_OFFSETS: [(f64, f64); 10] = [
    (8.0, 66.675),
    (7.0, 57.15),
    (6.5, 52.38),
    (6.25, 50.0),
    (6.0, 47.625),
    (5.5, 42.8625),
    (4.5, 34.671),
    (4.0, 28.575),
    (3.0, 19.05),
    (2.0, 11.938),
];

fn stab_spacing_mm(key: &KleKey) -> Option<f64> {
    let span = if key.is_vertical_stab { key.height_u } else { key.width_u };
    STEM_OFFSETS.iter().find(|(units, _)| span >= units - 1e-6).map(|(_, offset)| *offset)
}

pub fn build_design(layout: &KleLayout, opts: &ImportOptions) -> (String, Value) {
    let (pitch_x, pitch_y, base_sw, base_sh) = if opts.switch_type == "choc" {
        (18.0, 17.0, 13.8, 13.8)
    } else {
        (19.05, 19.05, 14.0, 14.0)
    };
    let sw = (base_sw + 2.0 * opts.cutout_tolerance).max(6.0);
    let sh = (base_sh + 2.0 * opts.cutout_tolerance).max(6.0);

    // Compute key bounds in mm (KLE y is downward -> invert to +Y up)
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for k in &layout.keys {
        let kx = k.center_x_u * pitch_x;
        let ky = -k.center_y_u * pitch_y;
        // The box around the key as it is turned.
        let (sin, cos) = k.rot_deg.to_radians().sin_cos();
        let (w, h) = (k.width_u * pitch_x, k.height_u * pitch_y);
        let kw = w * cos.abs() + h * sin.abs();
        let kh = w * sin.abs() + h * cos.abs();
        min_x = min_x.min(kx - kw * 0.5);
        max_x = max_x.max(kx + kw * 0.5);
        min_y = min_y.min(ky - kh * 0.5);
        max_y = max_y.max(ky + kh * 0.5);
    }

    let plate_w = (max_x - min_x) + 2.0 * opts.margin;
    let plate_h = (max_y - min_y) + 2.0 * opts.margin;

    let (shift_x, shift_y, plate_ox, plate_oy) = if opts.origin == "top-left" {
        let sx = -(min_x - opts.margin);
        let sy = -(min_y - opts.margin);
        (sx, sy, 0.0, 0.0)
    } else {
        let cx = (min_x + max_x) * 0.5;
        let cy = (min_y + max_y) * 0.5;
        (-cx, -cy, -plate_w * 0.5, -plate_h * 0.5)
    };

    let mut features = vec![
        json!({
            "id": 1,
            "name": "Sketch1",
            "suppressed": false,
            "type": "sketch",
            "plane": {"type": "origin", "name": "XY"},
            "sketch": build_plate_sketch(plate_w, plate_h, opts.corner_radius, plate_ox, plate_oy)
        }),
        json!({
            "id": 2,
            "name": "Plate",
            "suppressed": false,
            // The cuts name this body in `participants`; without these it would be `Body1`.
            "body_names": ["Plate"],
            "requested_body_names": ["Plate"],
            "type": "extrude",
            "sketch": 1,
            "profiles": {"type": "drawn_material"},
            "extent": {"distance": fmt(opts.plate_thickness), "convention": "total_distance", "direction": "positive"},
            "operation": "new_body",
            "name_kept_by": []
        }),
    ];

    let mut next_id = 3u64;
    let mut stab_count = 0usize;

    for (idx, k) in layout.keys.iter().enumerate() {
        let kx = k.center_x_u * pitch_x + shift_x;
        let ky = -k.center_y_u * pitch_y + shift_y;
        // KLE clockwise rotation r corresponds to -r in +Y up
        let rot = -k.rot_deg;

        push_rect_cut(
            &mut features,
            &mut next_id,
            &format!("Switch_{}", idx + 1),
            [kx, ky],
            [sw, sh],
            rot,
            opts.plate_thickness,
        );

        let stem = stab_spacing_mm(k).filter(|_| opts.stabilizers != "none");
        stab_count += usize::from(stem.is_some());
        if let Some(off) = stem.filter(|_| opts.stabilizers == "cherry-pcb") {
            // On a tall key the wire side faces right.
            let turn = if k.is_vertical_stab { rot + 90.0 } else { rot };
            push_outline_cut(
                &mut features,
                &mut next_id,
                &format!("Stab_{}", idx + 1),
                [kx, ky],
                &cherry_outline(off, opts.cutout_tolerance),
                turn,
                opts.plate_thickness,
            );
        } else if let Some(off) = stem {
            let stab_w = (3.3 + 2.0 * opts.cutout_tolerance).max(2.0);
            let stab_h = (14.0 + 2.0 * opts.cutout_tolerance).max(8.0);
            let rad = rot.to_radians();
            for side in [-1.0f64, 1.0f64] {
                let (lx, ly) = if k.is_vertical_stab {
                    (0.0, side * off)
                } else {
                    (side * off, 0.0)
                };
                let sx = kx + lx * rad.cos() - ly * rad.sin();
                let sy = ky + lx * rad.sin() + ly * rad.cos();
                let (cw, ch) = if k.is_vertical_stab {
                    (stab_h, stab_w)
                } else {
                    (stab_w, stab_h)
                };
                push_rect_cut(
                    &mut features,
                    &mut next_id,
                    &format!("Stab_{}_{}", idx + 1, if side < 0.0 { "L" } else { "R" }),
                    [sx, sy],
                    [cw, ch],
                    rot,
                    opts.plate_thickness,
                );
            }
        }
    }

    let hole_dia = match opts.mounting_holes.as_str() {
        "m2" => Some(2.2),
        "m3" => Some(3.2),
        _ => None,
    };
    let mut mounting_count = 0usize;
    if let Some(dia) = hole_dia {
        let inset = (opts.margin * 0.5).max(dia * 0.8);
        let hole_coords = [
            (plate_ox + inset, plate_oy + inset),
            (plate_ox + plate_w - inset, plate_oy + inset),
            (plate_ox + plate_w - inset, plate_oy + plate_h - inset),
            (plate_ox + inset, plate_oy + plate_h - inset),
        ];
        for (i, (hx, hy)) in hole_coords.iter().enumerate() {
            let fid = next_id;
            next_id += 1;
            mounting_count += 1;
            features.push(json!({
                "id": fid,
                "name": format!("Mount_{}", i + 1),
                "suppressed": false,
                "type": "cylinder",
                "base": [round6(*hx), round6(*hy), -0.5],
                "axis": [0.0, 0.0, 1.0],
                "radius": fmt(dia * 0.5),
                "height": fmt(opts.plate_thickness + 1.0),
                "operation": "cut",
                "participants": ["Plate"],
                "name_kept_by": []
            }));
        }
    }

    let doc = json!({
        "format": "solidcraft/96",
        "name": "",
        "units": "mm",
        "params": [],
        "features": features,
        "next_id": next_id,
        "next_component_color_index": 0,
        "appearances": {
            "bodies": {
                "Plate": {
                    "name": "Anodized Aluminum",
                    "color": [56, 64, 77],
                    "opacity": 1.0
                }
            }
        }
    });

    let mut loss_items = Vec::new();
    if layout.skipped_decals > 0 {
        loss_items.push(json!({
            "severity": "info",
            "title": "Decal keys skipped",
            "subject": format!("{} decal key(s)", layout.skipped_decals),
            "message": "KLE decal elements (d: true) do not receive switch cutouts.",
            "code": "decals_skipped"
        }));
    }

    let report = json!({
        "summary": format!(
            "Imported {} × {} × {} mm KLE plate ({} keys, {} stabilizers, {} mounting holes)",
            round6(plate_w),
            round6(plate_h),
            round6(opts.plate_thickness),
            layout.keys.len(),
            stab_count,
            mounting_count
        ),
        "items": loss_items,
        "details": {
            "keys": layout.keys.len(),
            "stabilizers": stab_count,
            "mounting_holes": mounting_count,
            "plate_width_mm": round6(plate_w),
            "plate_height_mm": round6(plate_h),
            "skipped_decals": layout.skipped_decals
        }
    });

    (doc.to_string(), report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kle::parse_kle;

    #[test]
    fn stabilizers_follow_the_key_length() {
        let offset = |w: f64| {
            let layout = parse_kle(&format!(r#"[[{{"w":{w}}},"A"]]"#)).expect("valid KLE");
            stab_spacing_mm(&layout.keys[0])
        };
        assert_eq!(offset(1.75), None);
        assert_eq!(offset(2.75), Some(11.938));
        assert_eq!(offset(3.0), Some(19.05));
        assert_eq!(offset(6.25), Some(50.0));
        assert_eq!(offset(7.0), Some(57.15));
        assert_eq!(offset(10.0), Some(66.675));
    }

    #[test]
    fn cherry_cutouts_have_the_datasheet_sizes() {
        let outline = cherry_outline(11.938, 0.0);
        let range = |axis: usize| {
            let values = outline.iter().map(|p| p[axis]);
            (values.clone().fold(f64::INFINITY, f64::min), values.fold(f64::NEG_INFINITY, f64::max))
        };
        let (left, right) = range(0);
        assert!((right - (11.938 + 0.165 * 25.4)).abs() < 1e-9 && (left + right).abs() < 1e-9);
        let (bottom, top) = range(1);
        // 0.53 inch high in all, and 0.26 inch from the middle to the lower edge of the slot.
        assert!((top - bottom - 0.53 * 25.4).abs() < 1e-9);
        assert!((top - 0.224 * 25.4).abs() < 1e-9);
    }

    #[test]
    fn a_turned_key_stays_on_the_plate() {
        let layout = parse_kle(r#"[[{"r":90,"w":4},"A"]]"#).expect("valid KLE");
        let (_, report) = build_design(&layout, &ImportOptions::default());
        assert_eq!(report["details"]["plate_width_mm"], json!(19.05 + 12.0));
        assert_eq!(report["details"]["plate_height_mm"], json!(4.0 * 19.05 + 12.0));
    }

    #[test]
    fn every_cut_names_the_plate_body() {
        // A wide key and a rotated one: box, sketch-extrude and cylinder cuts.
        let layout = parse_kle(r#"[[{"w":2},"A"],[{"r":15,"rx":3,"ry":2},"B"]]"#).expect("valid KLE");
        let (design, _) = build_design(&layout, &ImportOptions::default());
        let design: Value = serde_json::from_str(&design).expect("valid design JSON");
        let features = design["features"].as_array().expect("features");
        assert_eq!(features[1]["body_names"], json!(["Plate"]));

        let cuts: Vec<_> = features.iter().filter(|f| f["operation"] == "cut").collect();
        // 2 switches, 1 stabilizer, 4 mounting holes.
        assert_eq!(cuts.len(), 7);
        for cut in cuts {
            assert_eq!(cut["participants"], features[1]["body_names"], "{}", cut["name"]);
        }
    }
}
