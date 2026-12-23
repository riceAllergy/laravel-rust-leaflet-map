import AppLayout from '../../layouts/AppLayout';

interface User { id: number; name: string; email: string; created_at: string; }
export default function Account({ user }: { user: User }) {
    return <AppLayout title="Account details" kicker="WORKSPACE / ACCOUNT" description="Identity and access for this private field workspace."><section className="detail-card account-card"><p className="eyebrow">YOUR PROFILE</p><dl className="detail-list"><div><dt>NAME</dt><dd>{user.name}</dd></div><div><dt>EMAIL</dt><dd>{user.email}</dd></div><div><dt>ACCOUNT ID</dt><dd className="mono">#{user.id.toString().padStart(6, '0')}</dd></div><div><dt>CREATED</dt><dd>{new Date(user.created_at).toLocaleDateString()}</dd></div></dl></section></AppLayout>;
}
