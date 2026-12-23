import { Link, router } from '@inertiajs/react';
import type { PropsWithChildren, ReactNode } from 'react';

interface AppLayoutProps extends PropsWithChildren {
    title: string;
    kicker?: string;
    description?: string;
    action?: ReactNode;
}

export default function AppLayout({ title, kicker = 'FIELD OPERATIONS', description, action, children }: AppLayoutProps) {
    return (
        <div className="app-shell">
            <aside className="sidebar">
                <Link href="/assets" className="brand-lockup" aria-label="Mapcraft Atlas home">
                    <span className="brand-mark"><span /></span>
                    <span className="brand-copy">
                        <strong>mapcraft</strong>
                        <small>ATLAS / FIELD SYSTEM</small>
                    </span>
                </Link>

                <div className="sidebar-rule" />
                <p className="nav-caption">WORKSPACE</p>
                <nav className="primary-nav" aria-label="Primary navigation">
                    <Link href="/assets" className="nav-link" aria-current={title === 'Your field atlas' ? 'page' : undefined}>
                        <span className="nav-icon nav-icon-map">⌖</span>
                        <span>Field atlas</span>
                        <span className="nav-indicator" />
                    </Link>
                    <Link href="/assets/create" className="nav-link">
                        <span className="nav-icon">＋</span>
                        <span>New location</span>
                    </Link>
                    <Link href="/account" className="nav-link">
                        <span className="nav-icon">◉</span>
                        <span>Account</span>
                    </Link>
                </nav>

                <div className="sidebar-spacer" />
                <div className="sidebar-note">
                    <span className="live-dot" />
                    <div>
                        <strong>Atlas is ready</strong>
                        <small>LOCAL WORKSPACE</small>
                    </div>
                </div>
                <button className="sidebar-logout" type="button" onClick={() => router.post('/logout')}>
                    <span>↗</span> Sign out
                </button>
                <div className="sidebar-foot">BUILT FOR THE FIELD <span>01—26</span></div>
            </aside>

            <main className="main-shell">
                <header className="topbar">
                    <div className="breadcrumb"><span>MAPCRAFT</span><i>/</i><strong>{kicker}</strong></div>
                    <div className="topbar-right"><span className="system-status"><span /> ALL SYSTEMS NORMAL</span><span className="topbar-divider" /> <span className="topbar-date">WEST SUMATRA · ID</span></div>
                </header>
                <section className="page-content">
                    <div className="page-heading">
                        <div>
                            <p className="eyebrow">{kicker}</p>
                            <h1>{title}</h1>
                            {description ? <p className="page-description">{description}</p> : null}
                        </div>
                        {action ? <div className="page-heading-action">{action}</div> : null}
                    </div>
                    {children}
                    <footer className="page-footer"><span>MAPCRAFT ATLAS</span><span>MAP DATA IS YOUR RESPONSIBILITY · VERIFY BEFORE USE</span><span>© 2026</span></footer>
                </section>
            </main>
        </div>
    );
}
