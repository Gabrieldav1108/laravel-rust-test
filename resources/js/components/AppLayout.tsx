import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Avatar } from './Avatar';

interface Props {
    title: string;
    children: ReactNode;
}

export function AppLayout({ title, children }: Props) {
    const { props, flash } = usePage();
    const { auth } = props;

    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-zinc-50 text-zinc-900">
                <nav className="border-b border-zinc-200 bg-white">
                    <div className="mx-auto flex max-w-5xl items-center justify-between gap-4 px-6 py-3">
                        <div className="flex items-center gap-6">
                            <Link href="/" className="font-semibold tracking-tight">
                                Posts
                            </Link>
                            {auth.can.manage_users && (
                                <Link href="/users" className="text-sm text-zinc-600 hover:text-zinc-900">
                                    Usuários
                                </Link>
                            )}
                        </div>

                        {auth.user ? (
                            <div className="flex items-center gap-3">
                                <Link
                                    href="/posts/create"
                                    className="rounded-lg bg-zinc-900 px-3 py-1.5 text-sm font-medium text-white hover:bg-zinc-700"
                                >
                                    Novo post
                                </Link>
                                <Link
                                    href={`/users/${auth.user.id}`}
                                    className="flex items-center gap-2 text-sm text-zinc-700 hover:text-zinc-900"
                                >
                                    <Avatar name={auth.user.name} size="sm" />
                                    {auth.user.name}
                                </Link>
                                <Link
                                    href="/logout"
                                    method="post"
                                    as="button"
                                    className="text-sm text-zinc-500 hover:text-zinc-900"
                                >
                                    Sair
                                </Link>
                            </div>
                        ) : (
                            <div className="flex items-center gap-3 text-sm">
                                <Link href="/login" className="text-zinc-600 hover:text-zinc-900">
                                    Entrar
                                </Link>
                                <Link
                                    href="/register"
                                    className="rounded-lg bg-zinc-900 px-3 py-1.5 font-medium text-white hover:bg-zinc-700"
                                >
                                    Criar conta
                                </Link>
                            </div>
                        )}
                    </div>
                </nav>

                <main className="mx-auto flex max-w-5xl flex-col gap-6 px-6 py-10">
                    {props.status && (
                        <div
                            role="status"
                            className="rounded-lg border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-800"
                        >
                            {props.status}
                        </div>
                    )}

                    {typeof flash.toast === 'string' && (
                        <div
                            role="status"
                            className="rounded-lg border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-800"
                        >
                            {flash.toast}
                        </div>
                    )}

                    {children}
                </main>
            </div>
        </>
    );
}
