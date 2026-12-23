# Contributing

## Setup

Follow the root [README](README.md) and [Laravel Rust guide](docs/LARAVEL_RUST.md). Never commit `.env`, database dumps, uploaded photos, generated secrets, or real user data.

## Pull request checklist

- [ ] The change has a clear, bounded purpose.
- [ ] Authorization and validation are enforced on the server.
- [ ] Database changes include a Rust migration and preserve nullable types correctly.
- [ ] New map code respects the pinned Leaflet 1.9.4 API.
- [ ] GeoJSON coordinates stay longitude-first; Leaflet `LatLng` coordinates stay latitude-first.
- [ ] Popup content uses text nodes or a trusted sanitization strategy, never direct interpolation of user input into HTML.
- [ ] Tests cover the main path and a relevant failure/edge case.
- [ ] Documentation and `.env.example` are updated when necessary.
- [ ] Rust formatting, tests, linting, TypeScript checks, and frontend build pass.

## Commands

```bash
python3 scripts/repo_preflight.py
cargo fmt --all
cargo test
cargo clippy --all-targets -- -D warnings
npm run check
npm run types:check
npm run build
```

## Dependency changes

Laravel Rust is pinned exactly because it is beta. Leaflet is pinned exactly at 1.9.4 by design. Do not change either version without a dedicated compatibility review and corresponding documentation update.
