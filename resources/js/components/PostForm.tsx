import { Form, Link } from '@inertiajs/react';

import type { Post } from '../types';
import { Field } from './Field';

interface Props {
    title: string;
    action: string;
    method: 'post' | 'put';
    submitLabel: string;
    post?: Post;
    cancelHref?: string;
}

export function PostForm({ title, action, method, submitLabel, post, cancelHref = '/' }: Props) {
    return (
        <section className="mx-auto flex w-full max-w-2xl flex-col gap-6 rounded-xl border border-zinc-200 bg-white p-6">
            <h1 className="text-xl font-semibold tracking-tight">{title}</h1>

            <Form action={action} method={method} disableWhileProcessing className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field label="Título" name="title" defaultValue={post?.title} error={errors.title} />
                        <Field label="Texto" name="body" defaultValue={post?.body} error={errors.body} multiline />

                        <div className="flex items-center justify-end gap-2">
                            <Link
                                href={cancelHref}
                                className="rounded-lg px-4 py-2 text-sm font-medium text-zinc-600 hover:bg-zinc-100"
                            >
                                Cancelar
                            </Link>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white hover:bg-zinc-700 disabled:opacity-50"
                            >
                                {processing ? 'Salvando…' : submitLabel}
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </section>
    );
}
