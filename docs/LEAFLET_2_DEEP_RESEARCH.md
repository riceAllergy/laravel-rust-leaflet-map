# Leaflet 2.0 deep research

**Research snapshot: 22 December 2026.** Sources are the official Leaflet install page, official GitHub releases, and the official `MIGRATION.md`. Re-check these pages before any future version decision because beta releases and plugin support can change.

## 1. Decision for this repository

The application intentionally remains on **Leaflet 1.9.4**. `package.json` pins `"leaflet": "1.9.4"` and retains 1.x typings via `@types/leaflet`. The implementation uses the 1.x API (`import L from 'leaflet'`, `L.map`, `L.tileLayer`, `L.marker`, `L.geoJSON`) and loads the CSS from `leaflet/dist/leaflet.css`.

Do not upgrade the runtime package as part of a routine dependency refresh. The official install page identifies `2.0.0-beta.6` as a beta and `1.9.4` as the last 1.x release; it explicitly recommends 1.9.4 for applications written for 1.x or plugins that have not moved to 2.0. A major-version migration requires an explicit branch, plugin inventory, code migration, browser testing, and lockfile review.

## 2. Release status and what changed recently

As of this research snapshot, the latest listed Leaflet 2.0 release is **2.0.0-beta.6**, published 3 December 2026. It is a pre-release, not a stable 2.0.0 release.

Release highlights documented by Leaflet:

- **2.0.0-beta.1:** modernization baseline. Leaflet 2 moves to ES modules, standardized ES6 classes, and Pointer Events, and targets modern evergreen browsers.
- **2.0.0-beta.2:** adds built-in fullscreen control, a way to translate built-in text, and improves canvas interaction with lower layers.
- **2.0.0-beta.4:** improves zoom animation with many markers, keyboard operation of the layers control, and `flyTo` jitter.
- **2.0.0-beta.5:** adds `ProjectedCRS`, described by the release notes as a core replacement for Proj4Leaflet for national grids and other projected coordinate systems.
- **2.0.0-beta.6:** reduces tile flicker during zooming out and on `redraw()` / `setUrl()`, fixes an iOS Safari crash on maps with large image overlays, improves non-animated zooms on maps with many vector layers (up to 2x in the release notes), and includes more than 20 bug fixes.

A later beta can still change APIs or defaults. Treat release highlights as signals to test, not as proof the app will become faster or safer without workload-specific benchmarks.

## 3. Major 1.x → 2.0 API changes

### Module loading and TypeScript

| Concern | Leaflet 1.x (this app) | Leaflet 2.0 |
|---|---|---|
| Main import | `import L from 'leaflet'` | `import * as L from 'leaflet'` or named imports |
| Global | Bundler default import; many integrations assume `L` | ESM build does not create `window.L`; `leaflet-global.js` is a separate compatibility build |
| Types | `@types/leaflet` | Types ship inside Leaflet; remove `@types/leaflet` |
| Event type | `LeafletMouseEvent` | `LeafletPointerEvent` |
| CSS | `import 'leaflet/dist/leaflet.css'` | Same CSS import remains supported |
| Deep imports | Some old deep imports may work | Imports from `leaflet/src/...` and `leaflet/dist/...` beyond documented assets no longer resolve |

2.0 is ESM-first. A classic non-module `<script src=".../leaflet.js">` flow is not interchangeable with the ESM build. If a legacy page genuinely needs a global, the project publishes `leaflet-global.js`; prefer the ESM package for a modern Vite application.

### Factories become class constructors

The lower-case factory methods are removed. The common mappings are:

| 1.x | 2.0 |
|---|---|
| `L.map(...)` | `new LeafletMap(...)` |
| `L.tileLayer(...)` | `new TileLayer(...)` |
| `L.marker(...)` | `new Marker(...)` |
| `L.geoJSON(...)` | `new GeoJSON(...)` |
| `L.latLng(...)` | `new LatLng(...)` |
| `L.control.layers(...)` | `new LayersControl(...)` |
| `L.control.scale(...)` | `new ScaleControl(...)` |

A 2.0 sample:

```ts
import { GeoJSON, LeafletMap, Marker, TileLayer, ZoomControl } from 'leaflet';
import 'leaflet/dist/leaflet.css';

const map = new LeafletMap('map').setView([-0.629967, 100.2701533], 13);
new ZoomControl({ position: 'bottomright' }).addTo(map);
new TileLayer('https://tiles.example.test/{z}/{x}/{y}.png', {
    maxZoom: 19,
    attribution: 'Map attribution',
}).addTo(map);
new Marker([-0.629967, 100.2701533]).addTo(map);
```

This is a **research example only**. Do not paste it into the currently pinned 1.9.4 app.

### Export names and class model

Several types that lived under nested namespaces become top-level exports: `Control.Zoom` → `ZoomControl`, `Control.Layers` → `LayersControl`, `TileLayer.WMS` → `WMSTileLayer`, `Icon.Default` → `DefaultIcon`, `CRS.EPSG3857` → `EPSG3857`, and CRS/projection/handler classes gain flat names. Review each constructor/import against the official migration table rather than relying on a global search-and-replace.

`L.Class.extend()` and `L.Control.extend()` are removed. Custom controls/layers should use ES classes, `extends`, `super()`, constructors, and static `defaultOptions`. The old `initialize()` setup method is not the new extension point. Plugin authors must update their extension and option-initialization logic.

### Pointer Events replace mouse-oriented events

Leaflet 2 uses the unified Pointer Events model for mouse, touch, and pen. The main renamed events are:

| 1.x event | 2.0 event |
|---|---|
| `mousedown` | `pointerdown` |
| `mouseup` | `pointerup` |
| `mousemove` | `pointermove` |
| `mouseover` | `pointerover` |
| `mouseout` | `pointerout` |
| `keypress` | `keydown` |

`click`, `dblclick`, and `contextmenu` remain. Pointer events also fire for touch and pen, which can change the number and type of events an app sees. If a handler is mouse-only, check `originalEvent.pointerType` instead of assuming every pointer is a mouse. `touchZoom` becomes `pinchZoom` (the old name is retained with a warning per the migration guide).

### Marker icons

Leaflet 2's default marker uses inline SVG and no longer relies on the PNG icon and shadow assets or `Icon.Default`. Remove 1.x workarounds that import `marker-icon.png`, `marker-icon-2x.png`, `marker-shadow.png`, mutate `_getIconUrl`, or install `leaflet-defaulticon-compatibility`. The default dimensions and shadow behavior also differ. Plugins such as rotated markers need their specific 2.0-compatible releases; the migration guide notes the old `rotationAngle` integration is not compatible with the new API.

### Utilities and options

Leaflet 2 removes several helpers that duplicate platform functionality: use `Object.assign`, `Function.prototype.bind`, `Object.create`, `Array.isArray`, `URLSearchParams`, `requestAnimationFrame`, `classList`, `remove`, and `replaceChildren` where appropriate. `DomEvent.addListener`/`removeListener` become `on`/`off`.

Notable map changes from the official guide:

- `preferCanvas: true` is removed. Use `renderer: new Canvas()` when a Canvas renderer is needed.
- Circle radius is now an option object, not the second positional argument.
- `LatLng` and `Point` are stricter about invalid values; use `LatLng.validate()` when optional or untrusted coordinates may be missing.
- `leaflet-dragging` moves from `body` to the map container.
- The map container gains `isolation: isolate`, affecting stacking contexts.
- Overlay content gets an extra `.leaflet-image-layer-clip` wrapper; CSS selectors that expected the image layer as a direct child need revision.
- `smoothFactor` changes from `1` to `0.5`; `inertiaMaxSpeed` from `Infinity` to `1400`; tile `referrerPolicy` from `false` to `strict-origin-when-cross-origin`; `tapHold` becomes on by default.
- `setView(center, zoom, true)` no longer forces reset; use `{ reset: true }`.

The official migration guide marks some behavior changes as silent. A clean console is not sufficient: manually test keyboard interaction, pointer/touch behavior, rendering, CSS stacking, tiles, and vector interaction.

### Browser support

Leaflet 2 targets Baseline 2022 browsers (Safari 15.4+ according to the migration guide). Internet Explorer and other legacy browsers are dropped. Confirm this against the actual supported-device matrix before upgrading a public-sector or enterprise deployment with old managed browsers.

## 4. Plugin and ecosystem risks

Do not assume every 1.x plugin works with 2.0. Risks include:

- Plugins relying on `window.L`, CommonJS/AMD, or factory methods.
- Plugins subclassing `L.Class` or `L.Control` through `.extend()` or using `initialize()`.
- Plugins depending on internal paths, private fields, old icon PNGs, or DOM structure.
- Plugins with `@types/leaflet.*` declarations that still expect the DefinitelyTyped 1.x definitions.
- Plugins that listen for mouse events or depend on old mouse/touch behavior.
- Plugins pinned to `leaflet: ^1.x` peer dependencies, which may reject 2.0 beta prereleases.

The migration guide explains a dual-version plugin strategy, but application projects should prefer a plugin release that explicitly declares support for the exact Leaflet major in use. Review each plugin's own releases, peer dependencies, and issue tracker before selecting it. This repository deliberately has no extra Leaflet plugins to keep the migration surface small.

## 5. Map data, coordinates, and tile services

### Coordinate order

GeoJSON positions are `[longitude, latitude, optional altitude]` (WGS 84 / EPSG:4326). Leaflet `LatLng` arrays are `[latitude, longitude]`. The backend emits `[longitude, latitude]` for GeoJSON; the map picker calls back `(latitude, longitude)`. Keep conversions at named boundaries and never reverse array values by visual guesswork.

### OpenStreetMap raster tile policy

The starter uses `https://tile.openstreetmap.org/{z}/{x}/{y}.png` with visible OpenStreetMap attribution. The public OSM tile service is best-effort and has no SLA. The published tile policy requires the correct HTTPS URL, visible attribution, a valid identifying User-Agent, a valid Referer from web pages, and cache behavior that respects HTTP headers (or at least seven days when cache headers cannot be read). Bulk tile downloads, scraping, and prefetch features are prohibited. Do not send no-cache headers by default or suppress Referer with a restrictive referrer policy.

The browser's default request identity is not an app-specific service agreement. For production traffic, use a commercial/community tile provider whose terms and capacity fit the workload, or operate your own tile infrastructure. Keep URL and attribution configurable so a provider switch does not require a code release.

## 6. Migration plan when 2.0 becomes a deliberate target

Do this on a dedicated branch; do not combine it with Laravel Rust upgrades.

1. Confirm Leaflet 2 has a stable release suitable for the product, then select an exact stable version (not `beta` or a wildcard).
2. Inventory all map plugins, CSS selectors, custom controls, type imports, tests, and `window.L` assumptions.
3. Replace `leaflet` and `@types/leaflet` together; remove `@types/leaflet` only once the runtime is 2.x and the package's bundled types are active.
4. Convert default imports and factories to module/named imports and constructor APIs; update nested class names.
5. Update event listeners to Pointer Events and verify touch/pen interaction, click semantics, and keyboard access.
6. Port custom classes and remove old icon compatibility code; audit removed utilities and defaults.
7. Review overlay DOM/CSS, map stacking contexts, Canvas renderer configuration, `LatLng` validation, and changed defaults.
8. Replace unsupported plugins or pin compatible alternatives.
9. Run type checks and browser tests on the supported browser matrix; add tests for marker editing, popup text safety, map resize, layer interaction, and large GeoJSON.
10. Benchmark realistic tile/vector workloads and verify the tile provider's operational limits.

## 7. Current app compatibility inventory

| Current code | Why it is correct for 1.9.4 | Required future 2.0 work |
|---|---|---|
| `import L from 'leaflet'` | 1.x package default export | Namespace or named imports |
| `L.map(...)` | 1.x factory | `new LeafletMap(...)` |
| `L.tileLayer(...)` | 1.x factory | `new TileLayer(...)` |
| `L.marker(...)` | 1.x factory | `new Marker(...)` |
| `L.geoJSON(...)` | 1.x factory | `new GeoJSON(...)` |
| `L.LeafletMouseEvent` | 1.x event type | `LeafletPointerEvent` and inferred event types |
| `preferCanvas: true` | Valid 1.x map option | Remove; optionally configure `renderer: new Canvas()` |
| `@types/leaflet` | External 1.x declarations | Remove; use built-in types |
| `leaflet/dist/leaflet.css` | Supported stylesheet path | Still supported |

## Official sources

- [Leaflet installation and version guidance](https://leafletjs.com/install.html)
- [Official Leaflet releases](https://github.com/Leaflet/Leaflet/releases)
- [Official migration guide: 1.x to 2.0](https://github.com/Leaflet/Leaflet/blob/main/MIGRATION.md)
- [OpenStreetMap tile usage policy](https://operations.osmfoundation.org/policies/tiles/)
