use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

#[model]
pub struct Asset {
    pub id: i64,
    pub user_id: i64,
    pub owner: String,
    pub address: String,
    pub area_sqm: Option<f64>,
    pub category: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub photo_path: Option<String>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Asset {
    pub fn as_geojson_feature(&self) -> Value {
        json!({
            "type": "Feature",
            "id": self.id,
            "geometry": {
                "type": "Point",
                "coordinates": [self.longitude, self.latitude]
            },
            "properties": {
                "id": self.id,
                "owner": self.owner,
                "address": self.address,
                "category": self.category,
                "area_sqm": self.area_sqm,
                "url": format!("/assets/{}", self.id)
            }
        })
    }
}
