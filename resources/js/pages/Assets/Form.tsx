import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import AppLayout from '../../layouts/AppLayout';
import AssetMap from '../../components/AssetMap';
import type { AssetRecord, MapConfig } from '../../types';

interface Props {
    map: MapConfig;
    asset?: AssetRecord;
}

interface FormData {
    owner: string;
    address: string;
    area_sqm: number | null;
    category: string;
    latitude: number;
    longitude: number;
    notes: string;
    photo: File | null;
}

export default function AssetFormPage({ map, asset }: Props) {
    const editing = Boolean(asset);
    const form = useForm<FormData>({
        owner: asset?.owner ?? '',
        address: asset?.address ?? '',
        area_sqm: asset?.area_sqm ?? null,
        category: asset?.category ?? '',
        latitude: asset?.latitude ?? map.default_latitude,
        longitude: asset?.longitude ?? map.default_longitude,
        notes: asset?.notes ?? '',
        photo: null,
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            category: data.category.trim() || null,
            notes: data.notes.trim() || null,
            area_sqm: data.area_sqm,
        }));
        if (asset) {
            form.put(`/assets/${asset.id}`, { forceFormData: true });
        } else {
            form.post('/assets', { forceFormData: true });
        }
    }

    return (
        <AppLayout
            title={editing ? 'Edit location record' : 'Register a location'}
            kicker={editing ? 'RECORD / EDIT' : 'NEW RECORD'}
            description="Capture the record, verify its position, and keep the field notes close to the map."
            action={<span className="form-step-count">{editing ? 'UPDATE' : '01'} <i>/</i> LOCATION DATA</span>}
        >
            <form className="asset-form-layout" onSubmit={submit}>
                <div className="form-column">
                    <section className="form-card">
                        <div className="form-card-heading"><span className="panel-index">A</span><div><h2>Record identity</h2><p>The person, property, and classification.</p></div></div>
                        <div className="form-grid">
                            <label className="field field-wide"><span>Owner / responsible party <b>*</b></span><input value={form.data.owner} onChange={(e) => form.setData('owner', e.target.value)} placeholder="e.g. Balai Adat Nagari" autoComplete="name" />{form.errors.owner && <small className="field-error">{form.errors.owner}</small>}</label>
                            <label className="field field-wide"><span>Full address <b>*</b></span><input value={form.data.address} onChange={(e) => form.setData('address', e.target.value)} placeholder="Street, village, district, regency" />{form.errors.address && <small className="field-error">{form.errors.address}</small>}</label>
                            <label className="field"><span>Category</span><select value={form.data.category} onChange={(e) => form.setData('category', e.target.value)}><option value="">Choose category</option><option>Residential</option><option>Commercial</option><option>Agriculture</option><option>Public facility</option><option>Industrial</option><option>Other</option></select>{form.errors.category && <small className="field-error">{form.errors.category}</small>}</label>
                            <label className="field"><span>Land area <i>m²</i></span><input type="number" min="0" step="0.01" value={form.data.area_sqm ?? ''} onChange={(e) => form.setData('area_sqm', e.target.value === '' ? null : Number(e.target.value))} placeholder="Optional" />{form.errors.area_sqm && <small className="field-error">{form.errors.area_sqm}</small>}</label>
                        </div>
                    </section>

                    <section className="form-card map-picker-card">
                        <div className="form-card-heading"><span className="panel-index">B</span><div><h2>Pin the location</h2><p>Click the map or drag the marker to refine its position.</p></div></div>
                        <div className="picker-map"><AssetMap config={map} latitude={form.data.latitude} longitude={form.data.longitude} onPick={(lat, lng) => { form.setData('latitude', Number(lat.toFixed(7))); form.setData('longitude', Number(lng.toFixed(7))); }} /></div>
                        <div className="coordinate-grid">
                            <label className="field"><span>Latitude <b>*</b></span><input type="number" min="-90" max="90" step="0.0000001" value={form.data.latitude} onChange={(e) => form.setData('latitude', Number(e.target.value))} />{form.errors.latitude && <small className="field-error">{form.errors.latitude}</small>}</label>
                            <label className="field"><span>Longitude <b>*</b></span><input type="number" min="-180" max="180" step="0.0000001" value={form.data.longitude} onChange={(e) => form.setData('longitude', Number(e.target.value))} />{form.errors.longitude && <small className="field-error">{form.errors.longitude}</small>}</label>
                            <span className="coordinate-reference">WGS 84 / EPSG:4326</span>
                        </div>
                    </section>

                    <section className="form-card">
                        <div className="form-card-heading"><span className="panel-index">C</span><div><h2>Supporting details</h2><p>Optional photo and context for the next visit.</p></div></div>
                        <div className="form-grid">
                            <label className="field field-wide"><span>Location photo <i>JPG, PNG, WEBP · MAX 5 MB</i></span><input className="file-input" type="file" accept="image/jpeg,image/png,image/webp" onChange={(e) => form.setData('photo', e.target.files?.[0] ?? null)} />{asset?.photo_path && !form.data.photo ? <small className="field-hint">Current file: {asset.photo_path}</small> : null}{form.errors.photo && <small className="field-error">{form.errors.photo}</small>}</label>
                            <label className="field field-wide"><span>Field notes</span><textarea rows={4} value={form.data.notes} onChange={(e) => form.setData('notes', e.target.value)} placeholder="Access notes, condition, contact details, follow-up…" />{form.errors.notes && <small className="field-error">{form.errors.notes}</small>}</label>
                        </div>
                    </section>
                    <div className="form-actions"><span className="required-note"><b>*</b> REQUIRED FIELDS</span><div><a href={asset ? `/assets/${asset.id}` : '/assets'} className="button button-quiet">Cancel</a><button className="button button-primary" type="submit" disabled={form.processing}>{form.processing ? 'Saving…' : editing ? 'Save changes' : 'Create record'} <span>↗</span></button></div></div>
                    {form.hasErrors ? <p className="form-summary-error">Check the highlighted fields and try again.</p> : null}
                </div>
                <aside className="form-aside">
                    <div className="aside-sticky-card"><p className="eyebrow">POSITION CHECK</p><div className="coordinate-readout"><span>LATITUDE</span><strong>{form.data.latitude.toFixed(6)}</strong><span>LONGITUDE</span><strong>{form.data.longitude.toFixed(6)}</strong></div><div className="aside-divider" /><p className="aside-guidance">A point on this map is a coordinate reference, not a legal boundary or survey result. Verify critical locations with authoritative data.</p><a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noreferrer" className="aside-link">About map data ↗</a></div>
                </aside>
            </form>
        </AppLayout>
    );
}
