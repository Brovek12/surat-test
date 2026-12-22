import { Link } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';

const FITUR = [
    ['Nomor otomatis', 'Urutan dihitung per jenis surat dan per tahun.'],
    ['Anti dobel', 'Nomor dibuat di dalam transaksi database.'],
    ['Hak akses', 'Role dan izin untuk admin, staf, dan viewer.'],
];

export default function Landing() {
    return (
        <div className="bg-background text-foreground min-h-screen">
            <header className="flex items-center justify-between border-b px-6 py-4">
                <span className="font-semibold">No Surat</span>
                <Button asChild variant="outline"><Link href="/login">Masuk</Link></Button>
            </header>
            <main className="mx-auto max-w-4xl space-y-12 px-6 py-20 text-center">
                <section className="space-y-4">
                    <h1 className="text-4xl font-bold tracking-tight">Penomoran surat tanpa ribet</h1>
                    <p className="text-muted-foreground">Buat, simpan, dan lacak nomor surat kantor di satu tempat.</p>
                    <Button asChild size="lg"><Link href="/surat">Mulai sekarang</Link></Button>
                </section>
                <section className="grid gap-4 text-left md:grid-cols-3">
                    {FITUR.map(([judul, isi]) => (
                        <Card key={judul}>
                            <CardHeader><CardTitle>{judul}</CardTitle></CardHeader>
                            <CardContent className="text-muted-foreground text-sm">{isi}</CardContent>
                        </Card>
                    ))}
                </section>
            </main>
        </div>
    );
}