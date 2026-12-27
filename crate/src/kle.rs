use serde_json::Value;

#[derive(Debug, Clone)]
pub struct KleKey {
    pub center_x_u: f64,
    pub center_y_u: f64,
    pub width_u: f64,
    pub height_u: f64,
    pub rot_deg: f64,
    pub is_vertical_stab: bool,
}

#[derive(Debug, Clone)]
pub struct KleLayout {
    pub keys: Vec<KleKey>,
    pub skipped_decals: usize,
}

#[derive(Debug)]
pub enum KleError {
    InvalidInput(String),
    Unsupported(String),
}

/// Turns KLE's "Raw data" text into JSON: it has no brackets around the rows and no quotes around
/// the property names, as in `[{w:1.5},"Tab","Q"],`.
fn raw_data_to_json(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 64);
    out.push('[');
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            out.push(c);
            while let Some(c) = chars.next() {
                out.push(c);
                if c == '\\' {
                    out.extend(chars.next());
                } else if c == '"' {
                    break;
                }
            }
        } else if c.is_ascii_alphabetic() || c == '_' {
            let mut word = String::from(c);
            while let Some(c) = chars.next_if(|c| c.is_ascii_alphanumeric() || *c == '_') {
                word.push(c);
            }
            let mut rest = chars.clone();
            if rest.find(|c| !c.is_whitespace()) == Some(':') {
                out.push('"');
                out.push_str(&word);
                out.push('"');
            } else {
                out.push_str(&word);
            }
        } else {
            out.push(c);
        }
    }
    let rows = out.trim_end().trim_end_matches(',').len();
    out.truncate(rows);
    out.push(']');
    out
}

pub fn parse_kle(text: &str) -> Result<KleLayout, KleError> {
    let text = text.trim_start_matches('\u{feff}');
    // The downloaded file is JSON; the text in KLE's "Raw data" tab is not quite.
    let root: Value = match serde_json::from_str(text) {
        Ok(root) => root,
        Err(e) => serde_json::from_str(&raw_data_to_json(text))
            .map_err(|_| KleError::InvalidInput(format!("invalid JSON: {e}")))?,
    };

    let rows = root
        .as_array()
        .ok_or_else(|| KleError::InvalidInput("KLE layout must be a JSON array".to_string()))?;

    let mut keys = Vec::new();
    let mut skipped_decals = 0usize;

    let mut cur_y = 0.0f64;
    let mut cluster_x = 0.0f64;
    let mut cluster_y = 0.0f64;
    let mut rot_deg = 0.0f64;
    let mut rx = 0.0f64;
    let mut ry = 0.0f64;

    let mut found_row = false;

    for (idx, item) in rows.iter().enumerate() {
        if idx == 0 && item.is_object() {
            // Optional KLE metadata header object.
            continue;
        }
        let row = item.as_array().ok_or_else(|| {
            KleError::InvalidInput(format!("KLE row {} must be a JSON array", idx + 1))
        })?;
        found_row = true;

        let mut cur_x = cluster_x;
        let mut w = 1.0f64;
        let mut h = 1.0f64;
        let mut decal = false;

        for elem in row {
            if let Some(obj) = elem.as_object() {
                if let Some(v) = obj.get("r").and_then(Value::as_f64) {
                    rot_deg = v;
                }
                if let Some(v) = obj.get("rx").and_then(Value::as_f64) {
                    rx = v;
                    cluster_x = v;
                    cur_x = cluster_x;
                    cur_y = cluster_y;
                }
                if let Some(v) = obj.get("ry").and_then(Value::as_f64) {
                    ry = v;
                    cluster_y = v;
                    cur_y = cluster_y;
                }
                if let Some(v) = obj.get("x").and_then(Value::as_f64) {
                    cur_x += v;
                }
                if let Some(v) = obj.get("y").and_then(Value::as_f64) {
                    cur_y += v;
                }
                if let Some(v) = obj.get("w").and_then(Value::as_f64) {
                    w = v.max(0.25);
                }
                if let Some(v) = obj.get("h").and_then(Value::as_f64) {
                    h = v.max(0.25);
                }
                if let Some(v) = obj.get("d").and_then(Value::as_bool) {
                    decal = v;
                }
            } else if elem.is_string() {
                if decal {
                    skipped_decals += 1;
                } else {
                    let local_cx = cur_x + w * 0.5;
                    let local_cy = cur_y + h * 0.5;
                    let (cx, cy) = if rot_deg.abs() > 1e-6 {
                        let rad = rot_deg.to_radians();
                        let dx = local_cx - rx;
                        let dy = local_cy - ry;
                        (
                            rx + dx * rad.cos() - dy * rad.sin(),
                            ry + dx * rad.sin() + dy * rad.cos(),
                        )
                    } else {
                        (local_cx, local_cy)
                    };
                    keys.push(KleKey {
                        center_x_u: cx,
                        center_y_u: cy,
                        width_u: w,
                        height_u: h,
                        rot_deg,
                        is_vertical_stab: h >= 2.0 && h > w,
                    });
                }
                cur_x += w;
                w = 1.0;
                h = 1.0;
                decal = false;
            } else {
                return Err(KleError::InvalidInput(
                    "KLE row elements must be strings or property objects".to_string(),
                ));
            }
        }
        cur_y += 1.0;
    }

    if !found_row {
        return Err(KleError::InvalidInput(
            "KLE JSON contains no key rows".to_string(),
        ));
    }
    if keys.is_empty() {
        return Err(KleError::Unsupported(
            "KLE layout has no physical keys (only decals or empty rows)".to_string(),
        ));
    }

    Ok(KleLayout {
        keys,
        skipped_decals,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numpad_with_metadata_and_2u() {
        let raw = r#"[
          {"name":"Test Numpad"},
          ["7","8","9"],
          ["4","5","6"],
          ["1","2","3"],
          [{"w":2},"0","."]
        ]"#;
        let layout = parse_kle(raw).expect("valid KLE");
        assert_eq!(layout.keys.len(), 11);
        assert_eq!(layout.skipped_decals, 0);
        let zero = &layout.keys[9];
        assert!((zero.width_u - 2.0).abs() < 1e-6);
        assert!((zero.center_x_u - 1.0).abs() < 1e-6);
    }

    #[test]
    fn reads_raw_data_from_the_kle_website() {
        let raw = "\u{feff}{name:\"60%\"},\n[{a:7,w:1.5},\"Tab\",\"{x:1}\\n\\\"\"],\n[{r:15,rx:1,ry:2,d:true},\"A\",\"B\"],\n";
        let layout = parse_kle(raw).expect("raw data");
        assert_eq!(layout.keys.len(), 3);
        assert_eq!(layout.skipped_decals, 1);
        assert!((layout.keys[0].width_u - 1.5).abs() < 1e-9);
        assert!((layout.keys[2].rot_deg - 15.0).abs() < 1e-9);
    }

    #[test]
    fn skips_decals_and_rejects_empty() {
        let raw = r#"[[{"d":true},"Logo"]]"#;
        assert!(matches!(parse_kle(raw), Err(KleError::Unsupported(_))));
    }

    #[test]
    fn rejects_non_array() {
        assert!(matches!(parse_kle("{}"), Err(KleError::InvalidInput(_))));
    }
}
