import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import AppLayout from '@/components/AppLayout';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';

type Surat = { nomor: string; perihal: string };

export default function Index({ daftar, bisa_buat, bisa_admin }: { daftar: Surat[]; bisa_buat: boolean; bisa_admin: boolean }) {
    const form = useForm({ kode: 'SK', perihal: '' });

    function simpan(e: FormEvent) {
        e.preventDefault();
        form.post('/surat', { onSuccess: () => form.reset('perihal') });
    }

    return (
        <AppLayout admin={bisa_admin}>
        <main className="mx-auto max-w-2xl space-y-6 p-6">
            {bisa_buat && (
                <Card>
                    <CardHeader>
                        <CardTitle>Buat Nomor Surat</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={simpan} className="flex flex-col gap-3 sm:flex-row">
                            <Select value={form.data.kode} onValueChange={(v) => form.setData('kode', String(v))}>
                                <SelectTrigger className="sm:w-28">
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    {['SK', 'UND', 'ST'].map((k) => (
                                        <SelectItem key={k} value={k}>{k}</SelectItem>
                                    ))}
                                </SelectContent>
                            </Select>
                            <Input
                                placeholder="Perihal"
                                value={form.data.perihal}
                                onChange={(e) => form.setData('perihal', e.target.value)}
                                required
                            />
                            <Button type="submit" disabled={form.processing}>Buat Nomor</Button>
                        </form>
                        {form.errors.perihal && <p className="text-destructive mt-2 text-sm">{form.errors.perihal}</p>}
                    </CardContent>
                </Card>
            )}

            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>Nomor</TableHead>
                        <TableHead>Perihal</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {daftar.map((s) => (
                        <TableRow key={s.nomor}>
                            <TableCell>{s.nomor}</TableCell>
                            <TableCell>{s.perihal}</TableCell>
                        </TableRow>
                    ))}
                </TableBody>
            </Table>
        </main>
        </AppLayout>
    );
}