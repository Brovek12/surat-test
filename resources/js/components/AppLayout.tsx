import { Link, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Button } from '@/components/ui/button';

export default function AppLayout({ children, admin = false }: { children: ReactNode; admin?: boolean }) {
    const { url } = usePage();
    const menu = [
        { href: '/surat', label: 'Nomor Surat' },
        ...(admin ? [{ href: '/admin', label: 'User & Role' }] : []),
    ];

    return (
        <div className="bg-background text-foreground flex min-h-screen flex-col md:flex-row">
            <aside className="bg-muted/40 flex gap-2 border-b p-4 md:w-60 md:flex-col md:border-r md:border-b-0">
                <Link href="/" className="px-3 py-2 font-semibold">No Surat</Link>
                <nav className="flex gap-1 md:flex-col">
                    {menu.map((m) => (
                        <Link key={m.href} href={m.href}
                            className={`rounded-md px-3 py-2 text-sm ${url.startsWith(m.href) ? 'bg-muted font-medium' : 'text-muted-foreground hover:bg-muted'}`}>
                            {m.label}
                        </Link>
                    ))}
                </nav>
                <Button variant="outline" className="ml-auto md:mt-auto md:ml-0" onClick={() => router.post('/logout')}>
                    Keluar
                </Button>
            </aside>
            <div className="flex-1">{children}</div>
        </div>
    );
}