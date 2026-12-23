import AssetFormPage from './Form';
import type { AssetRecord, MapConfig } from '../../types';
export default function Edit({ map, asset }: { map: MapConfig; asset: AssetRecord }) {
    return <AssetFormPage map={map} asset={asset} />;
}
