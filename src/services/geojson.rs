use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

const MAX_FEATURES: usize = 50_000;
const MAX_ISSUES: usize = 200;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ValidationIssue {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GeoJsonSummary {
    pub valid: bool,
    pub feature_count: usize,
    pub geometry_counts: BTreeMap<String, usize>,
    pub position_count: usize,
    /// `[west, south, east, north]` in GeoJSON longitude/latitude order.
    pub bbox: Option<[f64; 4]>,
    pub issue_count: usize,
    pub issues_truncated: bool,
    pub issues: Vec<ValidationIssue>,
}

impl Default for GeoJsonSummary {
    fn default() -> Self {
        Self {
            valid: true,
            feature_count: 0,
            geometry_counts: BTreeMap::new(),
            position_count: 0,
            bbox: None,
            issue_count: 0,
            issues_truncated: false,
            issues: Vec::new(),
        }
    }
}

impl GeoJsonSummary {
    fn add_issue(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.valid = false;
        self.issue_count += 1;
        if self.issues.len() < MAX_ISSUES {
            self.issues.push(ValidationIssue {
                path: path.into(),
                message: message.into(),
            });
        } else {
            self.issues_truncated = true;
        }
    }

    fn add_position(&mut self, longitude: f64, latitude: f64, path: &str) {
        self.position_count += 1;

        let longitude_valid = (-180.0..=180.0).contains(&longitude);
        let latitude_valid = (-90.0..=90.0).contains(&latitude);

        if !longitude_valid {
            self.add_issue(path, "longitude must be between -180 and 180 degrees");
        }
        if !latitude_valid {
            self.add_issue(path, "latitude must be between -90 and 90 degrees");
        }
        if !longitude_valid || !latitude_valid {
            return;
        }

        match &mut self.bbox {
            Some([west, south, east, north]) => {
                *west = (*west).min(longitude);
                *south = (*south).min(latitude);
                *east = (*east).max(longitude);
                *north = (*north).max(latitude);
            }
            None => self.bbox = Some([longitude, latitude, longitude, latitude]),
        }
    }
}

/// Analyze a GeoJSON FeatureCollection and report coordinate bounds and structural errors.
///
/// GeoJSON uses `[longitude, latitude, optional altitude]`; Leaflet's LatLng constructor uses
/// `[latitude, longitude]`. This function intentionally validates the GeoJSON order only.
pub fn analyze_geojson(document: &Value) -> GeoJsonSummary {
    let mut summary = GeoJsonSummary::default();

    let Some(root) = document.as_object() else {
        summary.add_issue("$", "document must be a GeoJSON object");
        return summary;
    };

    if root.get("type").and_then(Value::as_str) != Some("FeatureCollection") {
        summary.add_issue("$.type", "top-level type must be FeatureCollection");
        return summary;
    }

    let Some(features) = root.get("features").and_then(Value::as_array) else {
        summary.add_issue("$.features", "features must be an array");
        return summary;
    };

    summary.feature_count = features.len();

    if features.len() > MAX_FEATURES {
        summary.add_issue("$.features", format!("feature count exceeds the limit of {MAX_FEATURES}"));
        return summary;
    }

    for (index, feature) in features.iter().enumerate() {
        let path = format!("$.features[{index}]");
        let Some(feature_object) = feature.as_object() else {
            summary.add_issue(&path, "feature must be an object");
            continue;
        };

        if feature_object.get("type").and_then(Value::as_str) != Some("Feature") {
            summary.add_issue(format!("{path}.type"), "feature type must be Feature");
            continue;
        }

        match feature_object.get("properties") {
            Some(properties) if properties.is_object() || properties.is_null() => {}
            Some(_) => summary.add_issue(format!("{path}.properties"), "feature properties must be an object or null"),
            None => summary.add_issue(format!("{path}.properties"), "feature properties member is required"),
        }

        if let Some(id) = feature_object.get("id") {
            if !id.is_string() && !id.is_number() {
                summary.add_issue(format!("{path}.id"), "feature id must be a string or number");
            }
        }

        let Some(geometry) = feature_object.get("geometry") else {
            summary.add_issue(format!("{path}.geometry"), "geometry property is required; use null for an unlocated feature");
            continue;
        };

        if geometry.is_null() {
            continue;
        }

        analyze_geometry(geometry, &format!("{path}.geometry"), &mut summary);
    }

    summary
}

fn analyze_geometry(geometry: &Value, path: &str, summary: &mut GeoJsonSummary) {
    let Some(object) = geometry.as_object() else {
        summary.add_issue(path, "geometry must be an object");
        return;
    };

    let Some(kind) = object.get("type").and_then(Value::as_str) else {
        summary.add_issue(format!("{path}.type"), "geometry type must be a string");
        return;
    };

    const SUPPORTED: [&str; 7] = [
        "Point",
        "MultiPoint",
        "LineString",
        "MultiLineString",
        "Polygon",
        "MultiPolygon",
        "GeometryCollection",
    ];

    if !SUPPORTED.contains(&kind) {
        summary.add_issue(format!("{path}.type"), format!("unsupported geometry type: {kind}"));
        return;
    }

    *summary.geometry_counts.entry(kind.to_owned()).or_default() += 1;

    if kind == "GeometryCollection" {
        let Some(geometries) = object.get("geometries").and_then(Value::as_array) else {
            summary.add_issue(format!("{path}.geometries"), "GeometryCollection geometries must be an array");
            return;
        };

        for (index, child) in geometries.iter().enumerate() {
            analyze_geometry(child, &format!("{path}.geometries[{index}]"), summary);
        }
        return;
    }

    let Some(coordinates) = object.get("coordinates") else {
        summary.add_issue(format!("{path}.coordinates"), "coordinates property is required");
        return;
    };

    let (depth, minimum_positions, closed_rings) = match kind {
        "Point" => (0, 1, false),
        "MultiPoint" => (1, 1, false),
        "LineString" => (1, 2, false),
        "MultiLineString" => (2, 2, false),
        "Polygon" => (2, 4, true),
        "MultiPolygon" => (3, 4, true),
        _ => unreachable!("GeometryCollection returned above"),
    };

    let start_count = summary.position_count;
    walk_coordinates(
        coordinates,
        &format!("{path}.coordinates"),
        depth,
        minimum_positions,
        closed_rings,
        summary,
    );

    if summary.position_count == start_count {
        summary.add_issue(format!("{path}.coordinates"), "geometry must contain at least one coordinate position");
    }
}

fn walk_coordinates(
    value: &Value,
    path: &str,
    depth: usize,
    minimum_positions: usize,
    closed_rings: bool,
    summary: &mut GeoJsonSummary,
) {
    if depth == 0 {
        analyze_position(value, path, summary);
        return;
    }

    let Some(items) = value.as_array() else {
        summary.add_issue(path, "coordinate nesting does not match the geometry type");
        return;
    };

    if items.is_empty() {
        summary.add_issue(path, "coordinate array is empty");
        return;
    }

    if depth == 1 {
        if items.len() < minimum_positions {
            summary.add_issue(
                path,
                format!("this coordinate sequence requires at least {minimum_positions} positions"),
            );
        }

        if closed_rings
            && items.len() >= 4
            && !matches!((items.first(), items.last()), (Some(first), Some(last)) if same_position(first, last))
        {
            summary.add_issue(path, "polygon linear rings must have identical first and last positions");
        }
    }

    for (index, child) in items.iter().enumerate() {
        walk_coordinates(
            child,
            &format!("{path}[{index}]"),
            depth - 1,
            minimum_positions,
            closed_rings,
            summary,
        );
    }
}

fn same_position(first: &Value, last: &Value) -> bool {
    let (Some(first), Some(last)) = (first.as_array(), last.as_array()) else {
        return false;
    };

    first.len() == last.len()
        && first.iter().zip(last.iter()).all(|(left, right)| {
            matches!((left.as_f64(), right.as_f64()), (Some(left), Some(right)) if left == right)
        })
}

fn analyze_position(value: &Value, path: &str, summary: &mut GeoJsonSummary) {
    let Some(items) = value.as_array() else {
        summary.add_issue(path, "a coordinate position must be an array");
        return;
    };

    if items.len() < 2 || items.iter().any(|item| !item.is_number()) {
        summary.add_issue(path, "a coordinate position needs at least two numeric dimensions");
        return;
    }

    let Some(longitude) = items[0].as_f64() else {
        summary.add_issue(path, "longitude is not a finite number");
        return;
    };
    let Some(latitude) = items[1].as_f64() else {
        summary.add_issue(path, "latitude is not a finite number");
        return;
    };

    summary.add_position(longitude, latitude, path);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::analyze_geojson;

    #[test]
    fn summarizes_a_point_feature_collection() {
        let input = json!({
            "type": "FeatureCollection",
            "features": [{
                "type": "Feature",
                "properties": {"name": "Field office"},
                "geometry": {"type": "Point", "coordinates": [100.27, -0.63]}
            }]
        });

        let summary = analyze_geojson(&input);
        assert!(summary.valid);
        assert_eq!(summary.feature_count, 1);
        assert_eq!(summary.position_count, 1);
        assert_eq!(summary.bbox, Some([100.27, -0.63, 100.27, -0.63]));
        assert_eq!(summary.geometry_counts.get("Point"), Some(&1));
    }

    #[test]
    fn rejects_out_of_range_latitude_and_longitude() {
        let input = json!({
            "type": "FeatureCollection",
            "features": [{
                "type": "Feature",
                "geometry": {"type": "Point", "coordinates": [181.0, 91.0]},
                "properties": {}
            }]
        });

        let summary = analyze_geojson(&input);
        assert!(!summary.valid);
        assert_eq!(summary.issue_count, 2);
        assert!(summary.bbox.is_none());
    }

    #[test]
    fn calculates_bounds_for_nested_line_and_polygon_positions() {
        let input = json!({
            "type": "FeatureCollection",
            "features": [
                {"type":"Feature", "properties":{}, "geometry":{"type":"LineString", "coordinates":[[100.0,-1.0],[101.0,0.0]]}},
                {"type":"Feature", "properties":{}, "geometry":{"type":"Polygon", "coordinates":[[[99.0,-2.0],[102.0,-2.0],[102.0,2.0],[99.0,-2.0]]]} }
            ]
        });

        let summary = analyze_geojson(&input);
        assert!(summary.valid);
        assert_eq!(summary.position_count, 6);
        assert_eq!(summary.bbox, Some([99.0, -2.0, 102.0, 2.0]));
    }

    #[test]
    fn permits_null_geometry_and_geometry_collections() {
        let input = json!({
            "type": "FeatureCollection",
            "features": [
                {"type":"Feature", "geometry":null, "properties":{}},
                {"type":"Feature", "geometry":{"type":"GeometryCollection", "geometries":[
                    {"type":"Point", "coordinates":[10.0,20.0]}
                ]}, "properties":{}}
            ]
        });

        let summary = analyze_geojson(&input);
        assert!(summary.valid);
        assert_eq!(summary.feature_count, 2);
        assert_eq!(summary.position_count, 1);
        assert_eq!(summary.geometry_counts.get("GeometryCollection"), Some(&1));
        assert_eq!(summary.geometry_counts.get("Point"), Some(&1));
    }

    #[test]
    fn rejects_polygon_with_wrong_nesting_or_unclosed_ring() {
        let wrong_nesting = json!({
            "type": "FeatureCollection",
            "features": [{
                "type": "Feature",
                "properties": {},
                "geometry": {"type": "Polygon", "coordinates": [[100.0, -1.0], [101.0, 0.0]]}
            }]
        });
        let malformed = analyze_geojson(&wrong_nesting);
        assert!(!malformed.valid);

        let unclosed_ring = json!({
            "type": "FeatureCollection",
            "features": [{
                "type": "Feature",
                "geometry": {"type": "Polygon", "coordinates": [[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]]},
                "properties": {}
            }]
        });
        let malformed = analyze_geojson(&unclosed_ring);
        assert!(!malformed.valid);
        assert!(malformed.issues.iter().any(|issue| issue.message.contains("identical first and last")));
    }

    #[test]
    fn treats_integer_and_float_zero_as_the_same_ring_position() {
        let input = json!({
            "type": "FeatureCollection",
            "features": [{
                "type": "Feature",
                "properties": {},
                "geometry": {"type": "Polygon", "coordinates": [[[0, 0], [1, 0], [1, 1], [0.0, 0.0]]]},
            }]
        });

        assert!(analyze_geojson(&input).valid);
    }

    #[test]
    fn rejects_non_feature_collection_roots() {
        let summary = analyze_geojson(&json!({"type":"Point", "coordinates":[1,2]}));
        assert!(!summary.valid);
        assert_eq!(summary.issues[0].path, "$.type");
    }
}
