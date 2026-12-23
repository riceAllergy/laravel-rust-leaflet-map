import { Link, router } from '@inertiajs/react';
import AppLayout from '../../layouts/AppLayout';
import AssetMap from '../../components/AssetMap';
import type { AssetRecord, MapConfig } from '../../types';

export default function Show({ asset, map }: { asset: AssetRecord; map: MapConfig }) {
    function remove() {
        if (window.confirm(`Delete the location record for ${asset.owner}? This cannot be undone.`)) {
            router.delete(`/assets/${asset.id}`);
        }
    }
    return (
        <AppLayout title={asset.owner} kicker="LOCATION / DETAIL" description={asset.address} action={<div className="button-group"><Link href={`/assets/${asset.id}/edit`} className="button button-outline">Edit record</Link><button type="button" onClick={remove} className="button button-danger">Delete</button></div>}>
            <div className="detail-layout">
                <section className="detail-map"><AssetMap config={map} geojson={{ type: 'FeatureCollection', features: [{ type: 'Feature', id: asset.id, geometry: { type: 'Point', coordinates: [asset.longitude, asset.latitude] }, properties: { id: asset.id, owner: asset.owner, address: asset.address, category: asset.category, area_sqm: asset.area_sqm, url: `/assets/${asset.id}` } }] }} /></section>
                <section className="detail-card"><p className="eyebrow">RECORD INFORMATION</p><dl className="detail-list"><div><dt>RESPONSIBLE PARTY</dt><dd>{asset.owner}</dd></div><div><dt>ADDRESS</dt><dd>{asset.address}</dd></div><div><dt>CATEGORY</dt><dd>{asset.category || 'Not classified'}</dd></div><div><dt>AREA</dt><dd>{asset.area_sqm ? `${asset.area_sqm.toLocaleString()} m²` : 'Not recorded'}</dd></div><div><dt>LATITUDE</dt><dd className="mono">{asset.latitude.toFixed(7)}</dd></div><div><dt>LONGITUDE</dt><dd className="mono">{asset.longitude.toFixed(7)}</dd></div><div><dt>CREATED</dt><dd>{new Date(asset.created_at).toLocaleString()}</dd></div><div><dt>LAST UPDATED</dt><dd>{new Date(asset.updated_at).toLocaleString()}</dd></div></dl>{asset.notes ? <div className="detail-notes"><span>FIELD NOTES</span><p>{asset.notes}</p></div> : null}{asset.photo_path ? <div className="detail-photo"><span>ATTACHED PHOTO</span><img src={`/storage/${asset.photo_path}`} alt={`Location photograph for ${asset.owner}`} /></div> : null}</section>
            </div>
        </AppLayout>
    );
}
