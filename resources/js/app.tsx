import '../css/app.css';
import 'leaflet/dist/leaflet.css';

import { createInertiaApp, router } from '@inertiajs/react';

void createInertiaApp({
    progress: { color: '#c6ef75' },
});

if (import.meta.env.DEV) {
    document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'visible') {
            router.reload({ only: ['status'] });
        }
    });
}
