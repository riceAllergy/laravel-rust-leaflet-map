use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct MapConfig {
    pub default_latitude: f64,
    pub default_longitude: f64,
    pub default_zoom: u8,
    pub tile_url: String,
    pub tile_attribution: String,
    pub max_zoom: u8,
}

impl Default for MapConfig {
    fn default() -> Self {
        Self {
            default_latitude: -0.629967,
            default_longitude: 100.2701533,
            default_zoom: 13,
            tile_url: "https://tile.openstreetmap.org/{z}/{x}/{y}.png".to_owned(),
            tile_attribution: "&copy; <a href=\"https://www.openstreetmap.org/copyright\">OpenStreetMap</a> contributors".to_owned(),
            max_zoom: 19,
        }
    }
}

impl MapConfig {
    pub fn from_env() -> Self {
        let mut config = Self::default();
        config.default_latitude = env_f64("MAP_DEFAULT_LAT", config.default_latitude, -90.0, 90.0);
        config.default_longitude = env_f64("MAP_DEFAULT_LNG", config.default_longitude, -180.0, 180.0);
        config.max_zoom = env_u8("MAP_MAX_ZOOM", config.max_zoom, 1, 22);
        config.default_zoom = env_u8("MAP_DEFAULT_ZOOM", config.default_zoom, 1, 19)
            .min(config.max_zoom);
        config.tile_url = env_string("MAP_TILE_URL", config.tile_url);
        if !valid_tile_url(&config.tile_url) {
            config.tile_url = Self::default().tile_url;
        }
        config.tile_attribution = env_string("MAP_TILE_ATTRIBUTION", config.tile_attribution);
        config
    }
}

fn env_string(name: &str, fallback: String) -> String {
    std::env::var(name).ok().filter(|value| !value.trim().is_empty()).unwrap_or(fallback)
}

fn env_f64(name: &str, fallback: f64, min: f64, max: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite() && (min..=max).contains(value))
        .unwrap_or(fallback)
}

fn valid_tile_url(value: &str) -> bool {
    value.starts_with("https://")
        && value.contains("{z}")
        && value.contains("{x}")
        && value.contains("{y}")
}

fn env_u8(name: &str, fallback: u8, min: u8, max: u8) -> u8 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse::<u8>().ok())
        .filter(|value| (min..=max).contains(value))
        .unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use super::MapConfig;

    #[test]
    fn defaults_are_a_valid_geographic_center() {
        let config = MapConfig::default();
        assert!((-90.0..=90.0).contains(&config.default_latitude));
        assert!((-180.0..=180.0).contains(&config.default_longitude));
        assert_eq!(config.default_zoom, 13);
        assert_eq!(config.max_zoom, 19);
    }

    #[test]
    fn accepts_https_tile_templates_with_xyz_placeholders() {
        assert!(super::valid_tile_url("https://tiles.example.test/{z}/{x}/{y}.png"));
    }

    #[test]
    fn rejects_insecure_or_incomplete_tile_templates() {
        assert!(!super::valid_tile_url("http://tiles.example.test/{z}/{x}/{y}.png"));
        assert!(!super::valid_tile_url("https://tiles.example.test/{z}/{x}.png"));
    }
}
