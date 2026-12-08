import { Link } from '@inertiajs/react';

import { formatDateTime } from '../lib/dates';
import type { Post } from '../types';
import { Avatar } from './Avatar';
import { LikeButton } from './LikeButton';

export function PostCard({ post }: { post: Post }) {
    return (
        <article className="flex flex-col gap-3 rounded-xl border border-zinc-200 bg-white p-5">
            {post.user && (
                <Link href={`/users/${post.user.id}`} className="flex items-center gap-2 text-sm text-zinc-600">
                    <Avatar name={post.user.name} size="sm" />
                    <span className="font-medium text-zinc-900">{post.user.name}</span>
                    <span aria-hidden>·</span>
                    <time dateTime={post.created_at}>{formatDateTime(post.created_at)}</time>
                </Link>
            )}

            <Link href={`/posts/${post.id}`} className="group flex flex-col gap-1">
                <h2 className="text-lg font-semibold tracking-tight group-hover:underline">{post.title}</h2>
                <p className="line-clamp-3 text-sm whitespace-pre-line text-zinc-600">{post.body}</p>
            </Link>

            <div>
                <LikeButton post={post} />
            </div>
        </article>
    );
}
