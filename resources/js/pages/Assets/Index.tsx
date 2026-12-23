import { Link } from '@inertiajs/react';
import AppLayout from '../../layouts/AppLayout';
import AssetMap from '../../components/AssetMap';
import type { AssetFeatureCollection, AssetRecord, MapConfig } from '../../types';

interface Props {
    assets: AssetRecord[];
    geojson: AssetFeatureCollection;
    map: MapConfig;
}

export default function Index({ assets, geojson, map }: Props) {
    const categories = new Set(assets.map((asset) => asset.category).filter((value): value is string => Boolean(value))); 
    const mapped = geojson.features.length;
    return (
        <AppLayout
            title="Your field atlas"
            description="A living index of the places, properties, and details you are responsible for."
            action={<Link className="button button-primary" href="/assets/create"><span>＋</span> Add a location</Link>}
        >
            <div className="stats-strip">
                <div className="stat-item"><span className="stat-label">REGISTERED LOCATIONS</span><strong>{assets.length.toString().padStart(2, '0')}</strong><small>IN THIS WORKSPACE</small></div>
                <div className="stat-item"><span className="stat-label">MAPPED POINTS</span><strong>{mapped.toString().padStart(2, '0')}</strong><small>GEOJSON FEATURES</small></div>
                <div className="stat-item"><span className="stat-label">CATEGORIES</span><strong>{categories.size.toString().padStart(2, '0')}</strong><small>UNIQUE TYPES</small></div>
                <div className="stats-aside"><span className="pulse-ring" /><div><strong>FIELD VIEW ACTIVE</strong><small>MAP LAYER · OPENSTREETMAP</small></div></div>
            </div>

            <div className="atlas-workspace">
                <section className="map-panel">
                    <div className="panel-topline"><div><span className="panel-index">01</span><strong>SPATIAL OVERVIEW</strong></div><span className="map-scale">INTERACTIVE MAP <i>·</i> WGS 84</span></div>
                    <div className="map-wrap"><AssetMap config={map} geojson={geojson} /></div>
                    <div className="map-legend"><span><i className="legend-point" /> REGISTERED LOCATION</span><span>SCROLL TO ZOOM <b>↗</b></span></div>
                </section>

                <section className="records-panel">
                    <div className="panel-topline"><div><span className="panel-index">02</span><strong>LOCATION REGISTER</strong></div><span className="record-count">{assets.length} RECORDS</span></div>
                    {assets.length === 0 ? (
                        <div className="empty-state">
                            <div className="empty-glyph">⌖</div>
                            <p className="eyebrow">NO LOCATIONS YET</p>
                            <h2>Start with a point on the map.</h2>
                            <p>Your first record becomes the beginning of your field atlas.</p>
                            <Link href="/assets/create" className="button button-dark">Create first location <span>↗</span></Link>
                        </div>
                    ) : (
                        <div className="record-list">
                            {assets.map((asset, index) => (
                                <Link href={`/assets/${asset.id}`} className="record-row" key={asset.id}>
                                    <span className="record-number">{(index + 1).toString().padStart(2, '0')}</span>
                                    <span className="record-main">
                                        <strong>{asset.owner}</strong>
                                        <small>{asset.address}</small>
                                        <span className="record-meta">{asset.category || 'UNCATEGORIZED'}{asset.area_sqm ? ` · ${asset.area_sqm.toLocaleString()} M²` : ''}</span>
                                    </span>
                                    <span className="record-arrow">↗</span>
                                </Link>
                            ))}
                        </div>
                    )}
                    <div className="records-bottom"><span>SHOWING LATEST RECORDS</span><span>MAX 2,000</span></div>
                </section>
            </div>

            <div className="coord-note"><span>COORDINATE REFERENCE</span><strong>WGS 84 / EPSG:4326</strong><span className="coord-hint">GeoJSON stores longitude before latitude. Map picker displays latitude / longitude.</span></div>
        </AppLayout>
    );
}
