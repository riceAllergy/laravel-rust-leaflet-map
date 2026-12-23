# Laravel Rust implementation notes

## Version and maturity

This project pins `laravel-rust = "=0.4.0"`. Laravel Rust is a full-stack Rust framework built on Axum and Tokio, with first-party routing, middleware, typed models, migrations, auth, validation, storage, queues, tests, and Inertia. It is **beta (0.x)**, and pre-1.0 releases may include breaking API and configuration changes. Keep the dependency pinned until an intentional upgrade branch has completed the checks in this guide.

## Toolchain

The current framework documentation requires Rust 1.99+ and Node.js 22.18+ on Node 22, 24.11+ on Node 24, or 26+. The frontend is React, TypeScript, Tailwind, Inertia, and Vite Plus. The Cargo package's library name is `app`, which is why imports use `crate::` inside the application and `app::` from external binaries/tests.

## Application composition

`src/app.rs` is the composition root. It registers migrations and schema, configures `model::Users<User>` as the session-backed authenticatable model, mounts web and API routes, installs the Inertia middleware, and exposes `/up`.

Keep the composition root declarative. Put domain behavior in handlers/services rather than adding business rules to the router or application builder.

## Routing and authentication

- Web routes receive browser/session middleware and CSRF protection.
- `/login` and `/register` are available to guests, with request throttles.
- Mutating account and asset operations are inside the authenticated route group.
- `/logout` is a POST route.
- Asset handlers verify ownership in the database query, not merely in the UI.

The route table is the authoritative list. Run `cargo run -- route:list` after adding routes.

## Typed models and IDs

`User` and `Asset` are declared with the framework model macro. IDs and `foreign_id` values map to Rust `i64`; keep route params and model properties aligned to that signed type. A schema/model mismatch is a compile-time concern, not a reason to cast IDs arbitrarily in handlers.

The `Asset` model keeps optional database columns as `Option<T>`. Do not turn empty form strings into sentinel values such as `0`, `"unknown"`, or an empty file path. Normalize optional text at the form boundary and preserve `None` in storage.

## Validation

`AssetForm` is a typed request struct. The rules constrain owner/address lengths, non-negative optional area, coordinate ranges, notes length, and an optional image upload with a 5 MiB cap. Validation executes before the handler's business logic. Keep browser-side constraints as usability hints only; server-side rules remain authoritative.

For new forms:

1. Define a dedicated input struct for the use case.
2. Attach authorization and field constraints to that struct.
3. Use `Valid<T>` in the handler signature.
4. Keep business invariants (such as ownership and cross-field rules) explicit in the handler or service.
5. Add valid and invalid test cases.

## Migrations and database

PostgreSQL is configured by default. Migrations live under `database/migrations/` as Rust functions and are included with the framework migration macro. The asset table has a cascading `user_id` foreign key and a composite user/update index. The current schema is deliberately relational and stores point coordinates as doubles.

Run `cargo run -- migrate` after setting `DATABASE_URL`. Use a production-like database engine for development and CI when practical.

## File storage

The optional image is stored on the framework's `public` disk under `asset-photos/`. Laravel Rust serves public-disk files under `/storage`, so a stored path such as `asset-photos/example.webp` is reachable at `/storage/asset-photos/example.webp`. This disk is public by design; do not store confidential uploads there.

The form must still be treated as untrusted even though it includes `accept=` in the browser. Keep the server image validation and the storage boundary. In production, prefer the framework's object-storage disk rather than node-local ephemeral storage.

## Inertia and React

Rust handlers return `inertia::render("Assets/Index", props! { ... })`; React pages receive those props as component inputs. Do not duplicate the same page data in a second fetch just to populate the first render. Keep the page resolver in `resources/js/app.tsx` and the root view in `resources/views/app.html`.

## Testing and upgrade procedure

The GeoJSON and map configuration modules include focused unit tests. Run at minimum:

```bash
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
npm run types:check
npm run check
npm run build
```

Before upgrading Laravel Rust:

1. Read the official upgrade guide and release notes for the target version.
2. Update the exact Cargo pin on a dedicated branch.
3. Regenerate `Cargo.lock` and read dependency changes.
4. Compile, run all Rust tests, lint, type-check, and build the frontend.
5. Exercise registration, sign-in/out, user isolation, create/update/delete, image lifecycle, GeoJSON, CSRF, and validation in an actual browser/database environment.
6. Deploy to a staging environment before production.

Official docs: [Laravel Rust](https://laravel.com/rust), [Installation](https://laravel.com/rust/docs/installation), [Models](https://laravel.com/rust/docs/models), [Validation](https://laravel.com/rust/docs/validation), [File storage](https://laravel.com/rust/docs/filesystem), [Testing](https://laravel.com/rust/docs/testing).
