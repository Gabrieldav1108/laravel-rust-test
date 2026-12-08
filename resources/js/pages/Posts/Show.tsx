import { Link } from '@inertiajs/react';

import { AppLayout } from '../../components/AppLayout';
import { Avatar } from '../../components/Avatar';
import { LikeButton } from '../../components/LikeButton';
import { formatDateTime } from '../../lib/dates';
import type { AuthUser, Post } from '../../types';

interface Props {
    post: Post;
    can: { update: boolean; delete: boolean };
    likers: AuthUser[];
}

export default function PostsShow({ post, can, likers }: Props) {
    return (
        <AppLayout title={post.title}>
            <article className="mx-auto flex w-full max-w-2xl flex-col gap-6 rounded-xl border border-zinc-200 bg-white p-6">
                <header className="flex flex-col gap-3">
                    <h1 className="text-2xl font-semibold tracking-tight">{post.title}</h1>

                    {post.user && (
                        <Link href={`/users/${post.user.id}`} className="flex items-center gap-2 text-sm text-zinc-600">
                            <Avatar name={post.user.name} size="sm" />
                            <span className="font-medium text-zinc-900">{post.user.name}</span>
                            <span aria-hidden>·</span>
                            <time dateTime={post.created_at}>{formatDateTime(post.created_at)}</time>
                        </Link>
                    )}
                </header>

                <div className="leading-relaxed whitespace-pre-line text-zinc-700">{post.body}</div>

                <footer className="flex items-center justify-between gap-4 border-t border-zinc-100 pt-4">
                    <LikeButton post={post} />

                    {(can.update || can.delete) && (
                        <div className="flex items-center gap-2">
                            {can.update && (
                                <Link
                                    href={`/posts/${post.id}/edit`}
                                    className="rounded-md px-3 py-1.5 text-sm font-medium text-zinc-700 hover:bg-zinc-100"
                                >
                                    Editar
                                </Link>
                            )}
                            {can.delete && (
                                <Link
                                    href={`/posts/${post.id}`}
                                    method="delete"
                                    as="button"
                                    onBefore={() => confirm('Apagar este post?')}
                                    className="rounded-md px-3 py-1.5 text-sm font-medium text-red-600 hover:bg-red-50"
                                >
                                    Apagar
                                </Link>
                            )}
                        </div>
                    )}
                </footer>
            </article>

            <Likers likers={likers} total={post.likes_count ?? likers.length} />
        </AppLayout>
    );
}

function Likers({ likers, total }: { likers: AuthUser[]; total: number }) {
    const hidden = total - likers.length;

    return (
        <section className="mx-auto flex w-full max-w-2xl flex-col gap-4 rounded-xl border border-zinc-200 bg-white p-6">
            <h2 className="font-semibold">
                Curtido por <span className="font-normal text-zinc-500">({total})</span>
            </h2>

            {likers.length === 0 ? (
                <p className="text-sm text-zinc-500">Ninguém curtiu este post ainda.</p>
            ) : (
                <ul className="flex flex-col divide-y divide-zinc-100">
                    {likers.map((liker) => (
                        <li key={liker.id}>
                            <Link
                                href={`/users/${liker.id}`}
                                className="flex items-center gap-3 py-2 text-sm hover:text-zinc-600"
                            >
                                <Avatar name={liker.name} />
                                <span className="font-medium">{liker.name}</span>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}

            {hidden > 0 && <p className="text-sm text-zinc-500">e mais {hidden} pessoas.</p>}
        </section>
    );
}
