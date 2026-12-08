import { Form, Link } from '@inertiajs/react';

import { AppLayout } from '../../components/AppLayout';
import { Field } from '../../components/Field';

export default function Login() {
    return (
        <AppLayout title="Entrar">
            <section className="mx-auto flex w-full max-w-sm flex-col gap-6 rounded-xl border border-zinc-200 bg-white p-6">
                <div>
                    <h1 className="text-xl font-semibold tracking-tight">Entrar</h1>
                    <p className="text-sm text-zinc-500">Bem-vindo de volta.</p>
                </div>

                <Form action="/login" method="post" disableWhileProcessing className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <Field label="E-mail" name="email" type="email" error={errors.email} autoComplete="email" />
                            <Field
                                label="Senha"
                                name="password"
                                type="password"
                                error={errors.password}
                                autoComplete="current-password"
                            />

                            <label className="flex items-center gap-2 text-sm text-zinc-600">
                                <input type="checkbox" name="remember" value="true" className="size-4" />
                                Lembrar de mim
                            </label>

                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white hover:bg-zinc-700 disabled:opacity-50"
                            >
                                {processing ? 'Entrando…' : 'Entrar'}
                            </button>
                        </>
                    )}
                </Form>

                <p className="text-center text-sm text-zinc-500">
                    Não tem conta?{' '}
                    <Link href="/register" className="font-medium text-zinc-900 underline underline-offset-4">
                        Criar conta
                    </Link>
                </p>
            </section>
        </AppLayout>
    );
}
