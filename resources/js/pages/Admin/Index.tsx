import { router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import AppLayout from '@/components/AppLayout';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

type User = { id: number; name: string; email: string; role: string };

const ROLE = ['admin', 'staf', 'viewer'];
const IZIN = ['surat.lihat', 'surat.buat', 'user.kelola'];
const kotak = 'border-input bg-background rounded-md border p-2 text-sm';

export default function Index({ users, izin }: { users: User[]; izin: string[] }) {
    const form = useForm({ name: '', email: '', password: '', role: 'viewer' });

    function tambah(e: FormEvent) {
        e.preventDefault();
        form.post('/admin/users', { onSuccess: () => form.reset() });
    }

    return (
        <AppLayout admin>
        <main className="mx-auto max-w-2xl space-y-8 p-6">
            <form onSubmit={tambah} className="grid gap-3">
                <h1 className="text-xl font-semibold">Tambah User</h1>
                <Input placeholder="Nama" value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} required />
                <Input type="email" placeholder="Email" value={form.data.email} onChange={(e) => form.setData('email', e.target.value)} required />
                <Input type="password" placeholder="Password (min. 8)" value={form.data.password} onChange={(e) => form.setData('password', e.target.value)} required minLength={8} />
                <select className={kotak} value={form.data.role} onChange={(e) => form.setData('role', e.target.value)}>
                    {ROLE.map((r) => <option key={r}>{r}</option>)}
                </select>
                <Button type="submit" disabled={form.processing}>Tambah</Button>
                {Object.values(form.errors).map((p) => <p key={p} className="text-destructive text-sm">{p}</p>)}
            </form>

            <table className="w-full text-sm">
                <tbody>
                    {users.map((u) => (
                        <tr key={u.id} className="border-b">
                            <td className="py-2">{u.name}</td>
                            <td>{u.email}</td>
                            <td>
                                <select className={kotak} value={u.role}
                                    onChange={(e) => router.post('/admin/role', { user_id: u.id, role: e.target.value })}>
                                    {u.role === '-' && <option>-</option>}
                                    {ROLE.map((r) => <option key={r}>{r}</option>)}
                                </select>
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>

            <table className="w-full text-sm">
                <thead>
                    <tr><th className="text-left">Izin</th>{ROLE.map((r) => <th key={r}>{r}</th>)}</tr>
                </thead>
                <tbody>
                    {IZIN.map((p) => (
                        <tr key={p} className="border-b">
                            <td className="py-2">{p}</td>
                            {ROLE.map((r) => (
                                <td key={r} className="text-center">
                                    <input type="checkbox" checked={izin.includes(`${r}:${p}`)}
                                        disabled={r === 'admin' && p === 'user.kelola'}
                                        onChange={(e) => router.post('/admin/izin', { role: r, izin: p, aktif: e.target.checked })} />
                                </td>
                            ))}
                        </tr>
                    ))}
                </tbody>
            </table>
        </main>
        </AppLayout>
    );
}