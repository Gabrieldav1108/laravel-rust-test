import { Link } from '@inertiajs/react';

import { AppLayout } from '../components/AppLayout';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const titles: Record<number, string> = {
    403: 'Acesso negado',
    404: 'Página não encontrada',
    419: 'Página expirada',
    429: 'Muitas requisições',
    500: 'Erro no servidor',
    503: 'Serviço indisponível',
};

const descriptions: Record<number, string> = {
    404: 'O que você procura não existe ou foi apagado.',
    419: 'Sua sessão expirou. Recarregue a página e tente de novo.',
    429: 'Você fez muitas requisições seguidas. Espere um pouco e tente de novo.',
    500: 'Algo deu errado do nosso lado. Tente novamente em instantes.',
    503: 'Estamos em manutenção. Volte em alguns minutos.',
};

export default function Error({ error }: Props) {
    const title = titles[error.status] ?? 'Algo deu errado';
    // A 403 carries the policy's own denial message, which explains what was refused...
    const description =
        error.status === 403 ? error.message : (descriptions[error.status] ?? 'Tente novamente em instantes.');

    return (
        <AppLayout title={title}>
            <section className="mx-auto flex w-full max-w-md flex-col items-center gap-3 rounded-xl border border-zinc-200 bg-white px-6 py-12 text-center">
                <span className="text-sm font-medium text-zinc-400">Erro {error.status}</span>
                <h1 className="text-xl font-semibold tracking-tight">{title}</h1>
                <p className="text-sm text-zinc-600">{description}</p>
                <Link
                    href="/"
                    className="mt-2 rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white hover:bg-zinc-700"
                >
                    Voltar para o início
                </Link>
            </section>
        </AppLayout>
    );
}
