import { AppLayout } from '../../components/AppLayout';
import type { Post } from '../../types';
import { PostForm } from '../../components/PostForm';

export default function PostsEdit({ post }: { post: Post }) {
    return (
        <AppLayout title="Editar post">
            <PostForm
                title="Editar post"
                action={`/posts/${post.id}`}
                method="put"
                submitLabel="Salvar alterações"
                post={post}
                cancelHref={`/posts/${post.id}`}
            />
        </AppLayout>
    );
}
