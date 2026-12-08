import { AppLayout } from '../../components/AppLayout';
import { PostForm } from '../../components/PostForm';

export default function PostsCreate() {
    return (
        <AppLayout title="Novo post">
            <PostForm title="Novo post" action="/posts" method="post" submitLabel="Publicar" />
        </AppLayout>
    );
}
