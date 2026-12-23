# Test strategy

The repository currently keeps focused unit tests beside the logic they exercise:

- `src/config/map.rs`: geographic defaults and HTTPS XYZ tile template validation.
- `src/services/geojson.rs`: FeatureCollection validation, geometry nesting, coordinate ranges, ring closure, geometry collections, and bounding boxes.

Run `python3 scripts/repo_preflight.py` for dependency-free repository checks, then `cargo test`. Extend this with framework HTTP tests for guest redirects, per-user asset isolation, form validation, upload validation, and CRUD lifecycle when the app is run against a test database. Exercise Inertia page props and browser behavior with a browser-level suite before production use.
