import { useEffect, useRef } from 'react';
import L from 'leaflet';
import type { AssetFeatureCollection, MapConfig } from '../types';

interface AssetMapProps {
    config: MapConfig;
    geojson?: AssetFeatureCollection;
    latitude?: number;
    longitude?: number;
    onPick?: (latitude: number, longitude: number) => void;
    height?: string;
    className?: string;
}

function popupNode(owner: string, address: string, url?: string): HTMLElement {
    const root = document.createElement('div');
    root.className = 'map-popup';
    const title = document.createElement('strong');
    title.textContent = owner;
    const detail = document.createElement('span');
    detail.textContent = address;
    root.append(title, detail);
    if (url) {
        const link = document.createElement('a');
        link.href = url;
        link.textContent = 'Open record →';
        root.append(link);
    }
    return root;
}

export default function AssetMap({
    config,
    geojson,
    latitude,
    longitude,
    onPick,
    height = '100%',
    className = '',
}: AssetMapProps) {
    const hostRef = useRef<HTMLDivElement | null>(null);
    const mapRef = useRef<L.Map | null>(null);
    const markerRef = useRef<L.Marker | null>(null);
    const onPickRef = useRef(onPick);
    const selectable = Boolean(onPick);

    useEffect(() => {
        onPickRef.current = onPick;
    }, [onPick]);

    useEffect(() => {
        if (!hostRef.current) return;

        const map = L.map(hostRef.current, {
            zoomControl: false,
            scrollWheelZoom: true,
            preferCanvas: true,
        }).setView([latitude ?? config.default_latitude, longitude ?? config.default_longitude], config.default_zoom);

        L.control.zoom({ position: 'bottomright' }).addTo(map);
        L.tileLayer(config.tile_url, {
            maxZoom: config.max_zoom,
            attribution: config.tile_attribution,
        }).addTo(map);

        if (selectable) {
            const marker = L.marker(
                [latitude ?? config.default_latitude, longitude ?? config.default_longitude],
                { draggable: true, autoPan: true },
            ).addTo(map);
            markerRef.current = marker;
            marker.on('dragend', () => {
                const point = marker.getLatLng();
                onPickRef.current?.(point.lat, point.lng);
            });
            map.on('click', (event: L.LeafletMouseEvent) => {
                marker.setLatLng(event.latlng);
                onPickRef.current?.(event.latlng.lat, event.latlng.lng);
            });
        }

        mapRef.current = map;
        return () => {
            map.remove();
            mapRef.current = null;
            markerRef.current = null;
        };
    }, [config, selectable]);

    useEffect(() => {
        const map = mapRef.current;
        if (!map || selectable || !geojson) return;

        const layer = L.geoJSON(geojson as GeoJSON.GeoJsonObject, {
            pointToLayer: (_feature, latlng) => L.circleMarker(latlng, {
                radius: 7,
                weight: 2,
                color: '#f5f7ef',
                fillColor: '#315b45',
                fillOpacity: 1,
            }),
            onEachFeature: (feature, featureLayer) => {
                const properties = feature.properties as AssetFeatureCollection['features'][number]['properties'];
                featureLayer.bindPopup(popupNode(properties.owner, properties.address, properties.url));
            },
        }).addTo(map);

        const bounds = layer.getBounds();
        if (bounds.isValid()) map.fitBounds(bounds.pad(0.16), { maxZoom: 15 });
        return () => { layer.remove(); };
    }, [geojson, selectable]);

    useEffect(() => {
        if (!selectable || !markerRef.current || latitude === undefined || longitude === undefined) return;
        markerRef.current.setLatLng([latitude, longitude]);
    }, [latitude, longitude, selectable]);

    return <div ref={hostRef} className={`atlas-map ${className}`} style={{ height }} aria-label="Interactive map" />;
}
