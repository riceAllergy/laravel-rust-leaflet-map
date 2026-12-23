# Architecture

## Runtime shape

Mapcraft Atlas is a **single native Rust web application**. Laravel Rust owns HTTP routing, middleware, sessions, authentication, validation, persistence, uploads, and response generation. Inertia transports page props to React without introducing a second application server or a separately maintained JSON API for every screen. Leaflet runs in the browser and renders the spatial interface.

```text
Browser
  React + TypeScript + Inertia
        | page visits / forms / XHR
        v
Laravel Rust application (Axum + Tokio)
  routes -> middleware -> handlers -> validation
                          |         -> typed models / queries
                          |         -> GeoJSON service
                          |         -> public file storage
                          v
                    PostgreSQL

Leaflet 1.9.4 in the browser
  OSM-compatible tile source + GeoJSON features + coordinate picker
```

There is no PHP runtime, Composer manifest, `artisan`, or secondary Rust microservice. Rust is the backend language and the Laravel Rust framework is the web application framework.

## Request flow

1. `src/app.rs` composes the application, migrations, embedded schema, session auth, web/API routes, Inertia middleware, and `/up` health check.
2. `src/routes/web.rs` declares the route table. Authentication routes are protected against already-authenticated visitors; asset routes are grouped behind `Authenticate`.
3. `src/http/handlers/` accepts typed form/query/path extractors, validates input, checks ownership, and orchestrates domain work.
4. `src/models/` defines strongly typed database rows. Query conditions are composed using model columns rather than raw SQL strings.
5. `src/services/geojson.rs` validates GeoJSON geometry shape, coordinate ranges, polygon ring closure, counts, and bounding boxes without depending on Leaflet.
6. Inertia handlers render named React page components with props. `resources/js/app.tsx` resolves them from `resources/js/pages/`.
7. `resources/js/components/AssetMap.tsx` owns the Leaflet map lifecycle, map picker events, map layers, and safe DOM popup content.

## Domain boundaries

- **User:** owns all location records created in their workspace.
- **Asset:** a location register entry with owner/responsible party, postal/location description, optional area and category, coordinates, optional photo, and field notes.
- **GeoJSON:** an interchange representation of point locations. It uses longitude-first coordinate arrays, independent of Leaflet's latitude-first map API.
- **Map configuration:** center, zoom limits, tile URL, and attribution are read from environment variables and validated before being sent to the browser.

## Security properties

- All asset operations require an authenticated `User`.
- Individual asset lookup filters on both the record ID and authenticated `user_id`. A missing or foreign record returns 404.
- The destructive operation uses HTTP `DELETE`, not a side-effecting `GET` route.
- Form inputs declare type and validation constraints; image input is constrained to images and 5 MiB.
- Popup fields are inserted with DOM `textContent`, not interpolated HTML.
- Tile URLs must use HTTPS and include `{z}`, `{x}`, and `{y}` placeholders; attribution is supplied separately.
- Application secrets belong in `.env` and never in committed source.

## Scale boundaries

The map view is intentionally capped at the latest 2,000 rows per user. The current page is designed as a readable starter, not as a high-density GIS client. Before scaling to large datasets, add server-side pagination/filtering, spatial indexes and bounding-box queries, marker clustering or vector tiles, and an explicit policy for tile-provider load. Consider a PostGIS workflow when spatial predicates or geometry storage become first-class requirements.

## Failure boundaries

A relational database write and a local file write are not one atomic transaction. This starter keeps image upload behavior simple, and operators should monitor orphan files after failed requests or interrupted deployments. A production system with high upload volume should move image lifecycle work into a durable job/outbox or reconcile storage against database references periodically.
