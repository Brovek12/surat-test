import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';

export default function Login() {
    const form = useForm({ email: '', password: '' });

    function masuk(e: FormEvent) {
        e.preventDefault();
        form.post('/login', { onFinish: () => form.reset('password') });
    }

    return (
        <main className="mx-auto max-w-sm p-6">
            <Card>
                <CardHeader>
                    <CardTitle>Masuk</CardTitle>
                </CardHeader>
                <CardContent>
                    <form onSubmit={masuk} className="space-y-3">
                        <Input type="email" placeholder="Email" value={form.data.email}
                            onChange={(e) => form.setData('email', e.target.value)} required />
                        <Input type="password" placeholder="Password" value={form.data.password}
                            onChange={(e) => form.setData('password', e.target.value)} required />
                        {form.errors.email && <p className="text-destructive text-sm">{form.errors.email}</p>}
                        <Button type="submit" className="w-full" disabled={form.processing}>Masuk</Button>
                    </form>
                </CardContent>
            </Card>
        </main>
    );
}
