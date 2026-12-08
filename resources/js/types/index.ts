export interface AuthUser {
    id: number;
    name: string;
}

export interface User {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    is_admin: boolean;
    created_at: string;
}

export interface Post {
    id: number;
    user_id: number;
    title: string;
    body: string;
    created_at: string;
    updated_at: string;
    user?: AuthUser;
    likes_count?: number;
    likes_exists?: boolean;
}

export interface PaginatorLink {
    url: string | null;
    label: string;
    page: number | null;
    active: boolean;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    links: PaginatorLink[];
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            status: string | null;
            auth: {
                user: AuthUser | null;
                can: { manage_users: boolean };
            };
        };
        flashDataType: {
            toast?: string;
        };
    }
}
