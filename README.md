# Mapcraft Atlas

A field-ready starter for private location registers, map-based CRUD, and GeoJSON work. It is a **native Laravel Rust application** with an Inertia React/TypeScript frontend and **Leaflet 1.9.4**. There is no PHP runtime, Composer project, Artisan application, or PHP sidecar.

The project is based on the uploaded `crud-map-laravel-leafletJS` repository. It preserves the original map-first property register while replacing its legacy Laravel 7/PHP architecture and repairing unsafe CRUD and mapping patterns.

> **Framework status:** Laravel Rust is currently beta (0.x). This repository pins `laravel-rust = 0.4.0`; expect pre-1.0 breaking changes and consult the matching versioned framework documentation before upgrading.

## What is included

- Native Rust server with Laravel Rust routing, middleware, typed models, migrations, authentication, validation, storage, and Inertia responses.
- React 19, TypeScript, Inertia, Tailwind CSS 4, Vite Plus, and Leaflet 1.9.4.
- Authenticated location CRUD with per-user record isolation.
- Click-to-place and draggable coordinate picker with range validation.
- GeoJSON `FeatureCollection` output and a Rust structural/coordinate analyzer.
- Validated image uploads on Laravel's public disk.
- PostgreSQL-first schema, health route, example environment, CI workflow, learning path, and migration/research guides.
- Leaflet 2.0 deep research and upgrade checklist, without changing the runtime Leaflet dependency.

## Requirements

- Rust 1.99 or later.
- Node.js 22.18 or later on Node 22, 24.11 or later on Node 24, or Node 26 or later.
- npm compatible with the installed Node version.
- PostgreSQL (the project is configured for PostgreSQL by default).
- Git.

## Local setup

```bash
cp .env.example .env
cargo run -- key:generate
```

Create the PostgreSQL database named `mapcraft_atlas`, or update `DATABASE_URL` in `.env` to an existing database. Then install frontend packages, apply the migrations, and start the app:

```bash
npm install
cargo run -- migrate
npm run dev
```

Open `http://127.0.0.1:8000`. The `dev` script starts the Rust server and Vite together. Register a user, then create location records from the map.

The example `.env` defaults the map to Pakandangan, West Sumatra. Configure the location, zoom, or tile provider through `MAP_DEFAULT_LAT`, `MAP_DEFAULT_LNG`, `MAP_DEFAULT_ZOOM`, `MAP_MAX_ZOOM`, `MAP_TILE_URL`, and `MAP_TILE_ATTRIBUTION`.

## Useful commands

```bash
# Repository and Rust
python3 scripts/repo_preflight.py
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo run -- route:list

# Frontend
npm run types:check
npm run check
npm run build

# Production binary and frontend assets
cargo build --release
npm run build
```

Generate and commit `Cargo.lock` and `package-lock.json` after the first dependency resolution so later builds use the exact dependency graph. Keep `.env`, production credentials, and real user data out of source control.

## Routes

| Method | Path | Purpose |
|---|---|---|
| GET | `/` | Redirect to sign-in or the location register |
| GET / POST | `/login` | Sign-in page and session login |
| GET / POST | `/register` | Registration page and account creation |
| POST | `/logout` | End the current session |
| GET | `/account` | Current authenticated account |
| GET | `/assets` | Register overview and map |
| GET | `/assets/create` | New location form |
| POST | `/assets` | Create location |
| GET | `/assets/{id}` | View a location |
| GET | `/assets/{id}/edit` | Edit form |
| PUT | `/assets/{id}` | Update location |
| DELETE | `/assets/{id}` | Delete location |
| GET | `/assets.geojson` | Authenticated GeoJSON `FeatureCollection` |
| POST | `/geojson/analyze` | Authenticated GeoJSON analysis |
| GET | `/api/version` | Small API/version response |
| GET | `/up` | Framework health check |

All location routes are behind authentication. Record lookup also scopes by the authenticated user's `user_id`; knowing another record's numeric ID is not enough to access or modify it.

## Project map

```text
src/
  app.rs                    Laravel Rust application composition
  config/map.rs             validated map and tile configuration
  http/handlers/             auth, home, and asset request handlers
  http/middleware/           shared Inertia props
  models/                    typed User and Asset models
  routes/                    web and API routes
  services/geojson.rs        GeoJSON validation and summary service
resources/
  js/components/AssetMap.tsx Leaflet 1.x map lifecycle and picker
  js/pages/                  Inertia React pages
  css/app.css                application and map styles
  views/app.html              Inertia root view
 database/migrations/        Rust migration functions
 docs/                       architecture, learning, migration, and research
 tests/                       test guidance; unit tests live beside Rust modules
```

## Leaflet version policy

The app intentionally stays on `leaflet: 1.9.4` and `@types/leaflet` 1.9.20+. The map component therefore uses the 1.x default import and factory API (`import L from 'leaflet'`, `L.map`, `L.tileLayer`, `L.marker`, and `L.geoJSON`). Do not paste Leaflet 2.0 examples into this component until the dependency and typings are deliberately migrated together.

Read [Leaflet 2.0 deep research](docs/LEAFLET_2_DEEP_RESEARCH.md) for the current beta status, API changes, compatibility risks, and a gated migration plan.

## Learning order

1. Follow [the learning path](docs/LEARNING_PATH.md) and run the existing CRUD flow.
2. Read [the architecture guide](docs/ARCHITECTURE.md), then trace a request from `routes/web.rs` to a handler, model, and Inertia page.
3. Learn [Laravel Rust patterns](docs/LARAVEL_RUST.md) for validation, authentication, typed database access, and files.
4. Study [the GeoJSON contract](docs/GEOJSON_CONTRACT.md), especially coordinate order and ring structure.
5. Explore [the original-data migration guide](docs/DATA_MIGRATION.md) before importing records from the older project.
6. Use the Leaflet 2 research guide as a reading exercise; keep the current runtime on 1.9.4.

## Important operational notes

- The default OpenStreetMap raster tile endpoint is suitable for light development/demo usage only. Visible attribution, a valid identifying User-Agent/Referer, and tile cache behavior matter; bulk downloads and prefetching are prohibited by the public tile policy. Use a tile provider or self-hosted service for production scale.
- A map marker is a coordinate, not a surveyed parcel boundary or legal ownership proof.
- The map page returns the latest 2,000 records per user. This is an intentional starter guardrail, not a substitute for cursor pagination or clustering at larger scale.
- Uploaded images use the public disk and are served below `/storage`. Do not use this disk for confidential files.
- Laravel Rust is beta. Pin the framework version and run the full CI suite before any framework upgrade.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Laravel Rust guide](docs/LARAVEL_RUST.md)
- [Leaflet 2.0 deep research](docs/LEAFLET_2_DEEP_RESEARCH.md)
- [GeoJSON contract](docs/GEOJSON_CONTRACT.md)
- [Legacy data migration](docs/DATA_MIGRATION.md)
- [Learning path and exercises](docs/LEARNING_PATH.md)
- [Deployment checklist](docs/DEPLOYMENT.md)
- [Contributing](CONTRIBUTING.md)
