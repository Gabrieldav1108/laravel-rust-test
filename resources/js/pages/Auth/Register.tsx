import { Form, Link } from '@inertiajs/react';

import { AppLayout } from '../../components/AppLayout';
import { Field } from '../../components/Field';

export default function Register() {
    return (
        <AppLayout title="Criar conta">
            <section className="mx-auto flex w-full max-w-sm flex-col gap-6 rounded-xl border border-zinc-200 bg-white p-6">
                <div>
                    <h1 className="text-xl font-semibold tracking-tight">Criar conta</h1>
                    <p className="text-sm text-zinc-500">Cadastre-se para publicar e curtir posts.</p>
                </div>

                <Form action="/register" method="post" disableWhileProcessing className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Nome" name="name" error={errors.name} autoComplete="name" />
                            <Field label="E-mail" name="email" type="email" error={errors.email} autoComplete="email" />
                            <Field
                                label="Senha"
                                name="password"
                                type="password"
                                error={errors.password}
                                autoComplete="new-password"
                                hint="Pelo menos 8 caracteres."
                            />
                            <Field
                                label="Confirmar senha"
                                name="password_confirmation"
                                type="password"
                                error={errors.password_confirmation}
                                autoComplete="new-password"
                            />

                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white hover:bg-zinc-700 disabled:opacity-50"
                            >
                                {processing ? 'Criando…' : 'Criar conta'}
                            </button>
                        </>
                    )}
                </Form>

                <p className="text-center text-sm text-zinc-500">
                    Já tem conta?{' '}
                    <Link href="/login" className="font-medium text-zinc-900 underline underline-offset-4">
                        Entrar
                    </Link>
                </p>
            </section>
        </AppLayout>
    );
}
