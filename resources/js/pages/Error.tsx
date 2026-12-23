import { Link } from '@inertiajs/react';

interface Props {
    error?: {
        status?: number;
        message?: string;
    };
}

export default function ErrorPage({ error }: Props) {
    const status = error?.status;
    const message = error?.message ?? (
        status === 404
            ? 'This record could not be found.'
            : status === 403
              ? 'You do not have permission to view this page.'
              : 'Something went wrong while processing this request.'
    );

    return (
        <main className="error-shell">
            <span className="eyebrow">MAPCRAFT ATLAS / {status ?? 'ERROR'}</span>
            <h1>Off the map.</h1>
            <p>{message}</p>
            <Link href="/assets" className="button button-primary">
                Return to atlas <span>↗</span>
            </Link>
        </main>
    );
}
