use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(serde_json::json!({
            "application": "Mapcraft Atlas",
            "framework": "Laravel Rust",
            "leaflet": "1.9.4"
        }))
    });
}
