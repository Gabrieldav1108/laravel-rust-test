import { Link, usePage } from '@inertiajs/react';

import { AppLayout } from '../../components/AppLayout';
import { PostCard } from '../../components/PostCard';
import type { Paginator, Post } from '../../types';

interface Props {
    posts: Paginator<Post>;
}

export default function PostsIndex({ posts }: Props) {
    const { auth } = usePage().props;

    return (
        <AppLayout title="Feed">
            <header className="flex items-end justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">Feed</h1>
                    <p className="text-sm text-zinc-500">{posts.total === 1 ? '1 post' : `${posts.total} posts`}</p>
                </div>
            </header>

            {posts.data.length === 0 ? (
                <section className="flex flex-col items-center gap-2 rounded-xl border border-dashed border-zinc-300 bg-white px-6 py-16 text-center">
                    <p className="font-medium">Nenhum post ainda</p>
                    <Link
                        href={auth.user ? '/posts/create' : '/register'}
                        className="text-sm text-zinc-600 underline underline-offset-4"
                    >
                        {auth.user ? 'Escreva o primeiro post' : 'Crie uma conta para escrever o primeiro post'}
                    </Link>
                </section>
            ) : (
                <div className="mx-auto flex w-full max-w-2xl flex-col gap-4">
                    {posts.data.map((post) => (
                        <PostCard key={post.id} post={post} />
                    ))}
                </div>
            )}

            {posts.last_page > 1 && <Pagination posts={posts} />}
        </AppLayout>
    );
}

function Pagination({ posts }: Props) {
    return (
        <nav aria-label="Paginação" className="flex flex-wrap justify-center gap-1">
            {posts.links.map((link, index) => {
                const label = link.label.replace('&laquo;', '«').replace('&raquo;', '»');

                if (!link.url) {
                    return (
                        <span key={index} className="px-3 py-1.5 text-sm text-zinc-300">
                            {label}
                        </span>
                    );
                }

                return (
                    <Link
                        key={index}
                        href={link.url}
                        preserveScroll={false}
                        className={`rounded-md px-3 py-1.5 text-sm ${
                            link.active ? 'bg-zinc-900 text-white' : 'text-zinc-600 hover:bg-zinc-200'
                        }`}
                    >
                        {label}
                    </Link>
                );
            })}
        </nav>
    );
}
