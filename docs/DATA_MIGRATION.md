# Migrating data from the original PHP repository

This guide maps the uploaded Laravel 7/PHP source table into the native Laravel Rust schema. It does not require retaining or running the old PHP application.

## Source and target schema

The original migration created a table named `asets` with these columns: `pemilik`, `alamat`, `luas`, `jenis`, `lat`, `lng`, `g1`, `g2`, `g3`, and `ket`, plus an integer primary key and timestamps. `lat` and `lng` were text columns. The old controller actively stored only `g1`; `g2` and `g3` existed in the migration but were not part of the working upload flow.

| Legacy `asets` field | New `assets` field | Migration rule |
|---|---|---|
| `id` | `id` | Keep only if sequence/ID collision strategy is planned; otherwise let target assign IDs and keep a source-ID mapping table. |
| `pemilik` | `owner` | Required text, maximum 180 characters. Trim whitespace. |
| `alamat` | `address` | Required text, maximum 500 characters. Trim whitespace. |
| `luas` | `area_sqm` | Optional `f64`; parse only after confirming the source's numeric locale/meaning. |
| `jenis` | `category` | Optional text, maximum 120 characters. |
| `lat` | `latitude` | Parse as finite numeric latitude in `[-90, 90]`. |
| `lng` | `longitude` | Parse as finite numeric longitude in `[-180, 180]`. |
| `g1` | `photo_path` | Copy a verified image into the public disk and store a relative `asset-photos/...` path. |
| `g2`, `g3` | — | No active controller behavior was found. Preserve separately only if another dataset proves they contain real images. |
| `ket` | `notes` | Optional text. |
| `created_at`, `updated_at` | same | Preserve valid timestamps or explicitly choose a documented fallback. |
| — | `user_id` | Required owner assignment in the new multi-user model. Decide which account owns legacy records before importing. |

## Preflight before conversion

1. Take a database backup and preserve an immutable copy of the old application and `asets` table.
2. Count source rows and inspect distinct values of `luas`, `jenis`, and coordinate formats.
3. Confirm whether `luas` uses decimal points, decimal commas, thousands separators, or text labels. For example, `1.000` is ambiguous between one and one thousand depending on locale. Do not blindly parse and silently alter area values.
4. Identify blank/malformed/out-of-range coordinates. Decide whether to reject, manually repair, or import without a location in a separate exception workflow; this schema currently requires both coordinates.
5. Decide the target user ID that owns the imported rows. Do not use a guessed user ID or rely on the old table's lack of ownership.
6. Check owner/address lengths against the new limits and retain an exception report for rows that exceed them.
7. Verify every `g1` filename exists, is a supported image, and does not collide with another file after moving it.

## Example PostgreSQL preflight queries

These are examples for a staged PostgreSQL copy of the old table. They are inspection queries, not an import script. Adapt names if the source DB schema differs.

```sql
-- Blank and malformed text coordinates.
SELECT id, lat, lng
FROM asets
WHERE NULLIF(BTRIM(lat), '') IS NULL
   OR NULLIF(BTRIM(lng), '') IS NULL
   OR BTRIM(lat) !~ '^-?[0-9]+(\.[0-9]+)?$'
   OR BTRIM(lng) !~ '^-?[0-9]+(\.[0-9]+)?$';

-- Numeric coordinates outside legal longitude/latitude ranges.
SELECT id, lat, lng
FROM asets
WHERE BTRIM(lat) ~ '^-?[0-9]+(\.[0-9]+)?$'
  AND BTRIM(lng) ~ '^-?[0-9]+(\.[0-9]+)?$'
  AND (BTRIM(lat)::numeric NOT BETWEEN -90 AND 90
       OR BTRIM(lng)::numeric NOT BETWEEN -180 AND 180);

-- Required text values or fields that exceed the new schema limits.
SELECT id, pemilik, alamat
FROM asets
WHERE NULLIF(BTRIM(pemilik), '') IS NULL
   OR NULLIF(BTRIM(alamat), '') IS NULL
   OR LENGTH(BTRIM(pemilik)) > 180
   OR LENGTH(BTRIM(alamat)) > 500;

-- Inspect area values before choosing a locale-aware conversion.
SELECT DISTINCT BTRIM(luas) AS raw_area
FROM asets
WHERE NULLIF(BTRIM(luas), '') IS NOT NULL
ORDER BY raw_area;
```

## Photo file migration

The old controller wrote images below `public/gambaraset` and stored the filename in `g1`. The new app stores images on Laravel Rust's public disk, which serves files below `/storage`.

For each verified `g1` file:

1. Check it exists in the old `public/gambaraset/` directory.
2. Verify its actual file signature/type; do not trust the extension alone.
3. Copy it to `storage/app/public/asset-photos/` under a collision-safe name.
4. Record the new relative path such as `asset-photos/old-123456.webp` in `assets.photo_path`.
5. Verify `/storage/asset-photos/old-123456.webp` loads after migration.
6. Keep an import report linking source `asets.id`, old filename, new filename, copy result, and any validation failure.

The legacy controller generated names using second-level timestamps, so collisions are possible. Do not overwrite a destination file without comparing it and retaining both source records in the audit report.

## Import transaction plan

A safe migration script should be idempotent and auditable:

- Import to a staging table or temporary database first.
- Normalize fields without discarding the raw legacy values.
- Assign a known `user_id`.
- Use a source-ID mapping table if target IDs are regenerated.
- Reject or quarantine rows that fail required fields or coordinate validation.
- Preserve source IDs and timestamps in audit metadata if useful.
- Copy photos separately and only after checking the new asset reference.
- Compare source row counts, imported row counts, rejected row counts, image counts, and coordinate bounds before cutover.

Do not write a production import command until the area format, user ownership, and invalid-row policy have been approved. Those business rules are not fully specified by the old source code.
