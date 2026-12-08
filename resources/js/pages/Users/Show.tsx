import { AppLayout } from '../../components/AppLayout';
import { Avatar } from '../../components/Avatar';
import { PostCard } from '../../components/PostCard';
import { formatDateTime } from '../../lib/dates';
import type { Post } from '../../types';

interface Props {
    user: { id: number; name: string; created_at: string; posts: Post[] };
}

export default function UsersShow({ user }: Props) {
    return (
        <AppLayout title={user.name}>
            <header className="mx-auto flex w-full max-w-2xl items-center gap-4">
                <Avatar name={user.name} size="lg" />
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">{user.name}</h1>
                    <p className="text-sm text-zinc-500">
                        {user.posts.length === 1 ? '1 post' : `${user.posts.length} posts`} · membro desde{' '}
                        {formatDateTime(user.created_at)}
                    </p>
                </div>
            </header>

            <div className="mx-auto flex w-full max-w-2xl flex-col gap-4">
                {user.posts.length === 0 ? (
                    <p className="rounded-xl border border-dashed border-zinc-300 bg-white px-6 py-12 text-center text-sm text-zinc-500">
                        {user.name} ainda não publicou nada.
                    </p>
                ) : (
                    user.posts.map((post) => <PostCard key={post.id} post={post} />)
                )}
            </div>
        </AppLayout>
    );
}
