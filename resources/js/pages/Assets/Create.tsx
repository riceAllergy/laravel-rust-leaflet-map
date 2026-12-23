import AssetFormPage from './Form';
import type { MapConfig } from '../../types';
export default function Create({ map }: { map: MapConfig }) {
    return <AssetFormPage map={map} />;
}
