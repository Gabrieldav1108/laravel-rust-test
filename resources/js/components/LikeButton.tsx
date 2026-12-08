import { Link, usePage } from '@inertiajs/react';

import type { Post } from '../types';

export function LikeButton({ post }: { post: Post }) {
    const { auth } = usePage().props;
    const liked = post.likes_exists ?? false;
    const count = post.likes_count ?? 0;

    const label = (
        <>
            <span aria-hidden>{liked ? '♥' : '♡'}</span>
            <span>{count}</span>
        </>
    );

    const className = `inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-sm transition ${
        liked
            ? 'border-rose-200 bg-rose-50 text-rose-600 hover:bg-rose-100'
            : 'border-zinc-200 text-zinc-600 hover:bg-zinc-100'
    }`;

    if (!auth.user) {
        return (
            <Link href="/login" className={className} title="Entre para curtir">
                {label}
            </Link>
        );
    }

    return (
        <Link
            href={`/posts/${post.id}/like`}
            method={liked ? 'delete' : 'post'}
            as="button"
            preserveScroll
            aria-pressed={liked}
            title={liked ? 'Descurtir' : 'Curtir'}
            className={className}
        >
            {label}
        </Link>
    );
}
