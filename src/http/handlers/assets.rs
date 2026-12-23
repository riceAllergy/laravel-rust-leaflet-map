use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::config::map::MapConfig;
use crate::models::{Asset, User};
use crate::services::geojson::analyze_geojson;

const MAX_ASSETS_ON_MAP: i64 = 2_000;

#[laravel::form]
#[validate(authenticated)]
pub struct AssetForm {
    #[validate(required, max_length = 180)]
    pub owner: String,
    #[validate(required, max_length = 500)]
    pub address: String,
    #[validate(min_value = 0.0)]
    pub area_sqm: Option<f64>,
    #[validate(max_length = 120)]
    pub category: Option<String>,
    #[validate(required, between(-90.0, 90.0))]
    pub latitude: f64,
    #[validate(required, between(-180.0, 180.0))]
    pub longitude: f64,
    #[validate(max_length = 5000)]
    pub notes: Option<String>,
    #[validate(image, max_kilobytes = 5120)]
    pub photo: Option<UploadedFile>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<inertia::Response> {
    let assets = Asset::query()
        .filter(Asset::user_id.eq(user.id))
        .order_by(Asset::updated_at.desc())
        .limit(MAX_ASSETS_ON_MAP)
        .get()
        .await?;
    let features = assets.iter().map(Asset::as_geojson_feature).collect::<Vec<_>>();
    let geojson = json!({ "type": "FeatureCollection", "features": features });
    let map = MapConfig::from_env();

    inertia::render("Assets/Index", props! { assets, geojson, map })
}

pub async fn create_page(Authenticated(_user): Authenticated<User>) -> laravel::Result<inertia::Response> {
    let map = MapConfig::from_env();
    inertia::render("Assets/Create", props! { map })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<AssetForm>,
) -> laravel::Result<Redirect> {
    let photo_path = match form.photo {
        Some(photo) => Some(photo.store("asset-photos").disk("public").await?),
        None => None,
    };

    let cleanup_path = photo_path.clone();
    if let Err(error) = create!(Asset {
        user_id: user.id,
        owner: &form.owner,
        address: &form.address,
        area_sqm: form.area_sqm,
        category: form.category,
        latitude: form.latitude,
        longitude: form.longitude,
        photo_path,
        notes: form.notes,
    })
    .await
    {
        if let Some(path) = cleanup_path {
            if let Ok(disk) = storage::disk("public") {
                let _ = disk.delete(&path).await;
            }
        }
        return Err(error);
    }

    Ok(Redirect::to("/assets"))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<inertia::Response> {
    let asset = find_owned_asset(user.id, id).await?;
    let map = MapConfig::from_env();
    inertia::render("Assets/Show", props! { asset, map })
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<inertia::Response> {
    let asset = find_owned_asset(user.id, id).await?;
    let map = MapConfig::from_env();
    inertia::render("Assets/Edit", props! { asset, map })
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<AssetForm>,
) -> laravel::Result<Redirect> {
    let mut asset = find_owned_asset(user.id, id).await?;
    let old_photo_path = asset.photo_path.clone();
    let new_photo_path = match form.photo {
        Some(photo) => Some(photo.store("asset-photos").disk("public").await?),
        None => None,
    };

    let mut change = asset
        .update()
        .owner(&form.owner)
        .address(&form.address)
        .area_sqm(form.area_sqm)
        .category(form.category)
        .latitude(form.latitude)
        .longitude(form.longitude)
        .notes(form.notes);

    if let Some(path) = new_photo_path.clone() {
        change = change.photo_path(Some(path));
    }

    if let Err(error) = change.await {
        if let Some(path) = new_photo_path.as_deref() {
            if let Ok(disk) = storage::disk("public") {
                let _ = disk.delete(path).await;
            }
        }
        return Err(error);
    }

    if new_photo_path.is_some() {
        if let Some(old_path) = old_photo_path {
            storage::disk("public")?.delete(&old_path).await?;
        }
    }

    Ok(Redirect::to(&format!("/assets/{id}")))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    let asset = find_owned_asset(user.id, id).await?;
    let photo_path = asset.photo_path.clone();
    asset.delete().await?;

    if let Some(path) = photo_path {
        storage::disk("public")?.delete(&path).await?;
    }

    Ok(Redirect::to("/assets"))
}

pub async fn geojson(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let assets = Asset::query()
        .filter(Asset::user_id.eq(user.id))
        .order_by(Asset::updated_at.desc())
        .limit(MAX_ASSETS_ON_MAP)
        .get()
        .await?;
    let features = assets.iter().map(Asset::as_geojson_feature).collect::<Vec<_>>();
    Ok(Json(json!({ "type": "FeatureCollection", "features": features })))
}

pub async fn analyze(
    Authenticated(_user): Authenticated<User>,
    Json(document): Json<Value>,
) -> laravel::Result<Json<Value>> {
    let summary = analyze_geojson(&document);
    Ok(Json(json!(summary)))
}

async fn find_owned_asset(user_id: i64, asset_id: i64) -> laravel::Result<Asset> {
    match Asset::query()
        .filter(Asset::id.eq(asset_id) & Asset::user_id.eq(user_id))
        .first()
        .await?
    {
        Some(asset) => Ok(asset),
        None => laravel::abort(404),
    }
}
