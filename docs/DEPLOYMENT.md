# Deployment checklist

## Before building

- Use a supported Rust and Node.js version (see `docs/LARAVEL_RUST.md`).
- Generate and commit `Cargo.lock` and `package-lock.json` after dependency resolution.
- Set `APP_ENV=production`, `APP_DEBUG=false`, a unique secret `APP_KEY`, the public `APP_URL`, and a least-privilege PostgreSQL URL.
- Keep secrets in the hosting platform's secret manager or server environment, never in Git.
- Configure the actual production tile provider URL and visible attribution. Do not assume the public OSM tile service has an SLA.
- Choose durable object storage for uploaded photos; local container disks may be ephemeral and are not shared between replicas.
- Confirm backup/restore and database migration procedures.

## Build

```bash
npm ci
npm run check
npm run build
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

## Release layout

Keep these paths alongside the executable (or mount them appropriately):

- `public/`, including built assets under `public/build/`;
- `resources/views/`, including the Inertia root view;
- `storage/`, for runtime files/logs if using local storage;
- `.env` or injected environment variables.

Start the release binary from the application root so relative paths resolve. Apply the migration command during the release/deploy phase, not on every application start:

```bash
./target/release/mapcraft-atlas migrate --force
./target/release/mapcraft-atlas
```

Use a process manager/container orchestrator to restart the service, collect logs, and probe `/up`. Ensure the production server can reach PostgreSQL and the chosen object store.

## Operational controls

- Never deploy with `APP_DEBUG=true`.
- Keep `APP_KEY` private and stable across restarts; rotating it invalidates encrypted cookies/sessions unless old keys are configured for rotation.
- Set upload limits and object-storage lifecycle/retention policies.
- Monitor failed writes and orphaned photo files; the database and file store do not share a transaction.
- Keep tile attribution visible and comply with the provider's usage policy.
- Test registration, login, logout, tenant/user isolation, CRUD, image serving/deletion, map picking, GeoJSON bounds, and error responses in staging.
- Laravel Rust is pre-1.0 beta. Freeze the exact framework version for each release and review API changes before upgrading.
