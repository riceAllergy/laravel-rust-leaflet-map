# Repository instructions

- This is a native **Laravel Rust** app. Do not introduce PHP, Composer, Artisan, or a separate PHP runtime.
- Keep `laravel-rust` pinned to the reviewed version until a deliberate framework upgrade is requested.
- Keep Leaflet at `1.9.4` and the matching `@types/leaflet` until a deliberate 2.0 migration is requested. The deep research document is not permission to upgrade the dependency.
- Verify framework APIs against Laravel Rust documentation for the exact Cargo version; beta APIs may change between releases.
- Use typed request structs and server-side authorization/validation for all user input.
- Every asset query and mutation must be scoped to the authenticated user's ID.
- Never use GET for mutations.
- GeoJSON position order is longitude, latitude; Leaflet map arrays are latitude, longitude.
- Do not interpolate untrusted strings into HTML or popup markup.
- Do not claim builds or tests pass unless they were actually run.

Before completing changes, run the checks in `CONTRIBUTING.md` whenever the required toolchains are available.
