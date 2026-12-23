export interface MapConfig {
    default_latitude: number;
    default_longitude: number;
    default_zoom: number;
    tile_url: string;
    tile_attribution: string;
    max_zoom: number;
}

export interface AssetRecord {
    id: number;
    user_id: number;
    owner: string;
    address: string;
    area_sqm: number | null;
    category: string | null;
    latitude: number;
    longitude: number;
    photo_path: string | null;
    notes: string | null;
    created_at: string;
    updated_at: string;
}

export interface AssetFeature {
    type: 'Feature';
    id: number;
    geometry: {
        type: 'Point';
        coordinates: [number, number];
    };
    properties: {
        id: number;
        owner: string;
        address: string;
        category: string | null;
        area_sqm: number | null;
        url: string;
    };
}

export interface AssetFeatureCollection {
    type: 'FeatureCollection';
    features: AssetFeature[];
}
