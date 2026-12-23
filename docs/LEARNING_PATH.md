# Learning path and exercises

This repository is designed to be read, run, modified, and extended. Follow the order below so each task builds on an existing working feature.

## Stage 1 — Trace the application

**Read:** `src/app.rs`, `src/routes/web.rs`, `src/http/handlers/home.rs`, `resources/js/app.tsx`, and `resources/views/app.html`.

**Exercise:** Add a `/about` page rendered with Inertia. Keep the handler small, add a React page, and register the route. Confirm it appears in `cargo run -- route:list`.

**Review questions:** Which layer owns route matching? Where is shared Inertia data injected? Why is the frontend not a separately deployed API client?

## Stage 2 — Typed models and ownership

**Read:** `src/models/user.rs`, `src/models/asset.rs`, `src/http/handlers/assets.rs`, and both migrations.

**Exercise:** Add a nullable `source_reference` column to assets and show it on the detail screen. Add a length validation and a migration. Keep the field nullable end-to-end.

**Challenge:** Write a test proving that a user cannot show, edit, update, or delete a row owned by a different user.

## Stage 3 — Validation and lifecycle

**Read:** `AssetForm`, `store`, `update`, and `destroy`.

**Exercise:** Add a category whitelist enforced on the server. Do not rely only on the HTML `<select>`.

**Challenge:** Implement an upload cleanup strategy so a failed DB write does not leave orphaned files. For production, compare a durable job/outbox approach with a periodic storage reconciliation task.

## Stage 4 — Leaflet fundamentals

**Read:** `resources/js/components/AssetMap.tsx` and `docs/LEAFLET_2_DEEP_RESEARCH.md`.

**Exercise:** Add a scale control and a map legend. Keep all map construction and cleanup in the map component.

**Challenge:** Add a selectable category layer, then make keyboard users able to focus and activate each location through the companion record list.

## Stage 5 — GeoJSON and spatial reasoning

**Read:** `src/services/geojson.rs`, `docs/GEOJSON_CONTRACT.md`, and `docs/samples/pakandangan-assets.geojson`.

**Exercise:** Add a Rust test for a MultiPolygon with two rings and an unclosed inner ring.

**Challenge:** Add a GeoJSON import workflow with a maximum upload size, feature count cap, validation report, and explicit preview/confirmation step before inserting records.

## Stage 6 — Production readiness

**Read:** `docs/DEPLOYMENT.md` and `docs/DATA_MIGRATION.md`.

**Exercise:** Move from local public-disk storage to an object-storage disk in a staging environment.

**Challenge:** Add spatial pagination by map bounds, a geospatial database index, and a performance test on a synthetic dataset. Keep an explicit maximum response size.

## Definition of done for every exercise

- Server-side validation exists for untrusted input.
- Authorization is checked on the server, not inferred from UI visibility.
- Tests cover expected behavior and at least one failure/edge case.
- No user-controlled string is injected as popup HTML.
- Coordinate order is documented and tested.
- The README/docs are updated when behavior or configuration changes.
- `cargo fmt`, `cargo test`, `cargo clippy`, TypeScript checking, and the frontend build pass.
