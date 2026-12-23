# GeoJSON contract

## Coordinate conventions

This application uses WGS 84 / EPSG:4326 for user-entered locations. A GeoJSON position is `[longitude, latitude, optional altitude]`. A Leaflet `LatLng` array is `[latitude, longitude]`. The backend `Asset::as_geojson_feature` emits longitude first; the React map uses Leaflet and displays the point in latitude/longitude order.

Example Pakandangan coordinate:

```json
{
  "type": "Feature",
  "id": 1,
  "geometry": {
    "type": "Point",
    "coordinates": [100.2701533, -0.629967]
  },
  "properties": {
    "owner": "Example field office",
    "address": "Pakandangan, West Sumatra",
    "category": "Public facility",
    "area_sqm": null,
    "url": "/assets/1"
  }
}
```

## Endpoint shape

`GET /assets.geojson` returns a `FeatureCollection` scoped to the authenticated user. Each stored asset is represented as a `Point` feature. The index page receives the same collection through Inertia props so its first render does not need a second fetch.

`POST /geojson/analyze` accepts a GeoJSON `FeatureCollection` and returns a summary with:

- `valid`: whether any structural or coordinate issue was found;
- `feature_count` and `geometry_counts`;
- `position_count`;
- `bbox`: `[west, south, east, north]`, or `null` if no valid positions exist;
- `issue_count`, `issues_truncated`, and a bounded issue sample.

The analyzer is a learning utility, not a replacement for a complete RFC 7946 validator or a GIS topology engine.

## Checks currently performed

- Top-level document is an object with `type: FeatureCollection` and an array of features.
- Each feature has `type: Feature`, a `properties` member that is an object or `null`, and a geometry member (which may be `null`).
- Feature IDs, when present, are string or numeric values.
- Supported geometry types are Point, MultiPoint, LineString, MultiLineString, Polygon, MultiPolygon, and GeometryCollection.
- Coordinate nesting matches the geometry type; coordinate positions have at least two numeric dimensions.
- Longitude and latitude fall within `[-180, 180]` and `[-90, 90]` respectively.
- LineStrings have at least two positions; polygon linear rings have at least four positions and matching first/last positions.
- The feature count is limited to 50,000 and the reported issue list is capped at 200 entries.

## Not checked

This analyzer does not prove polygon topology, self-intersection freedom, validity against an external cadastral dataset, geodesic area, datum transformation correctness, or legal parcel boundaries. It does not currently validate every optional GeoJSON member or CRS convention. Treat a valid result as a structural/coordinate sanity check only.

## Test ideas

- Swap coordinates in a fixture and verify the out-of-range check catches likely lat/lon inversion.
- Add altitude to a valid position and ensure the first two values still drive bounds.
- Test empty and one-position LineStrings.
- Test Polygon and MultiPolygon nesting with an unclosed outer or inner ring.
- Test nested GeometryCollections.
- Test a valid `null` geometry feature.
- Test feature count above the configured cap and issue truncation.
- Verify empty collections return `bbox: null`.
