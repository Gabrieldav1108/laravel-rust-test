import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { AppLayout } from '../../components/AppLayout';
import { Avatar } from '../../components/Avatar';
import { Field } from '../../components/Field';
import { formatDateTime } from '../../lib/dates';
import type { User } from '../../types';

interface Props {
    users: User[];
}

export default function UsersIndex({ users }: Props) {
    const [editingId, setEditingId] = useState<number | null>(null);
    const editing = users.find((user) => user.id === editingId);

    return (
        <AppLayout title="Usuários">
            <header className="flex items-end justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">Usuários</h1>
                    <p className="text-sm text-zinc-500">
                        {users.length === 1 ? '1 usuário cadastrado' : `${users.length} usuários cadastrados`}
                    </p>
                </div>
            </header>

            <div className="grid gap-8 lg:grid-cols-[1fr_20rem]">
                <UsersTable users={users} editingId={editing?.id} onEdit={setEditingId} />
                {editing ? (
                    <EditUserForm key={editing.id} user={editing} onDone={() => setEditingId(null)} />
                ) : (
                    <NewUserForm />
                )}
            </div>
        </AppLayout>
    );
}

interface UsersTableProps {
    users: User[];
    editingId?: number;
    onEdit: (id: number) => void;
}

function UsersTable({ users, editingId, onEdit }: UsersTableProps) {
    const { auth } = usePage().props;

    if (users.length === 0) {
        return (
            <section className="flex flex-col items-center justify-center gap-1 rounded-xl border border-dashed border-zinc-300 bg-white px-6 py-16 text-center">
                <p className="font-medium">Nenhum usuário ainda</p>
                <p className="text-sm text-zinc-500">Use o formulário ao lado para cadastrar o primeiro.</p>
            </section>
        );
    }

    return (
        <section className="overflow-hidden rounded-xl border border-zinc-200 bg-white">
            <table className="w-full text-left text-sm">
                <thead className="border-b border-zinc-200 bg-zinc-50 text-xs uppercase tracking-wide text-zinc-500">
                    <tr>
                        <th className="px-4 py-3 font-medium">Nome</th>
                        <th className="px-4 py-3 font-medium">E-mail</th>
                        <th className="px-4 py-3 font-medium">Criado em</th>
                        <th className="px-4 py-3" />
                    </tr>
                </thead>
                <tbody className="divide-y divide-zinc-100">
                    {users.map((user) => (
                        <tr key={user.id} className={user.id === editingId ? 'bg-zinc-100' : 'hover:bg-zinc-50'}>
                            <td className="px-4 py-3">
                                <div className="flex items-center gap-3">
                                    <Avatar name={user.name} />
                                    <span className="font-medium">{user.name}</span>
                                    {user.is_admin && (
                                        <span className="rounded-full bg-violet-100 px-2 py-0.5 text-xs font-medium text-violet-700">
                                            Admin
                                        </span>
                                    )}
                                </div>
                            </td>
                            <td className="px-4 py-3 text-zinc-600">
                                <div className="flex items-center gap-2">
                                    {user.email}
                                    {user.email_verified_at === null && (
                                        <span className="rounded-full bg-amber-100 px-2 py-0.5 text-xs text-amber-700">
                                            não verificado
                                        </span>
                                    )}
                                </div>
                            </td>
                            <td className="px-4 py-3 whitespace-nowrap text-zinc-500">
                                {formatDateTime(user.created_at)}
                            </td>
                            <td className="px-4 py-3 text-right whitespace-nowrap">
                                <button
                                    type="button"
                                    onClick={() => onEdit(user.id)}
                                    className="rounded-md px-2 py-1 text-xs font-medium text-zinc-700 hover:bg-zinc-200"
                                >
                                    Editar
                                </button>
                                <Link
                                    href={`/users/${user.id}`}
                                    className="rounded-md px-2 py-1 text-xs font-medium text-zinc-700 hover:bg-zinc-200"
                                >
                                    Perfil
                                </Link>
                                {user.id !== auth.user?.id && (
                                    <Link
                                        href={`/users/${user.id}`}
                                        method="delete"
                                        as="button"
                                        preserveScroll
                                        onBefore={() => confirm(`Remover ${user.name}?`)}
                                        className="rounded-md px-2 py-1 text-xs font-medium text-red-600 hover:bg-red-50"
                                    >
                                        Remover
                                    </Link>
                                )}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </section>
    );
}

function NewUserForm() {
    return (
        <section className="h-fit rounded-xl border border-zinc-200 bg-white p-5">
            <h2 className="mb-4 font-semibold">Novo usuário</h2>

            <Form action="/users" method="post" resetOnSuccess disableWhileProcessing className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field label="Nome" name="name" error={errors.name} autoComplete="name" />
                        <Field label="E-mail" name="email" type="email" error={errors.email} autoComplete="email" />
                        <Field
                            label="Senha"
                            name="password"
                            type="password"
                            error={errors.password}
                            autoComplete="new-password"
                        />
                        <Field
                            label="Confirmar senha"
                            name="password_confirmation"
                            type="password"
                            error={errors.password_confirmation}
                            autoComplete="new-password"
                        />
                        <AdminCheckbox />

                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-700 disabled:opacity-50"
                        >
                            {processing ? 'Salvando…' : 'Cadastrar'}
                        </button>
                    </>
                )}
            </Form>
        </section>
    );
}

interface EditUserFormProps {
    user: User;
    onDone: () => void;
}

function EditUserForm({ user, onDone }: EditUserFormProps) {
    const { auth } = usePage().props;
    const isSelf = user.id === auth.user?.id;

    return (
        <section className="h-fit rounded-xl border border-zinc-900 bg-white p-5">
            <div className="mb-4 flex items-center justify-between gap-2">
                <h2 className="font-semibold">Editar usuário</h2>
                <button
                    type="button"
                    onClick={onDone}
                    className="rounded-md px-2 py-1 text-xs font-medium text-zinc-500 hover:bg-zinc-100"
                >
                    Cancelar
                </button>
            </div>

            <Form
                action={`/users/${user.id}`}
                method="put"
                options={{ preserveScroll: true }}
                onSuccess={onDone}
                disableWhileProcessing
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Nome"
                            name="name"
                            defaultValue={user.name}
                            error={errors.name}
                            autoComplete="name"
                        />
                        <Field
                            label="E-mail"
                            name="email"
                            type="email"
                            defaultValue={user.email}
                            error={errors.email}
                            autoComplete="email"
                        />
                        <Field
                            label="Nova senha"
                            name="password"
                            type="password"
                            error={errors.password}
                            autoComplete="new-password"
                            hint="Deixe em branco para manter a senha atual."
                        />
                        <Field
                            label="Confirmar nova senha"
                            name="password_confirmation"
                            type="password"
                            error={errors.password_confirmation}
                            autoComplete="new-password"
                        />
                        <AdminCheckbox
                            defaultChecked={user.is_admin}
                            disabled={isSelf}
                            hint={isSelf ? 'Você não pode remover o seu próprio acesso de admin.' : undefined}
                        />

                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-700 disabled:opacity-50"
                        >
                            {processing ? 'Salvando…' : 'Salvar alterações'}
                        </button>
                    </>
                )}
            </Form>
        </section>
    );
}

interface AdminCheckboxProps {
    defaultChecked?: boolean;
    disabled?: boolean;
    hint?: string;
}

function AdminCheckbox({ defaultChecked, disabled, hint }: AdminCheckboxProps) {
    return (
        <div className="flex flex-col gap-1">
            <label className="flex items-center gap-2 text-sm text-zinc-700">
                <input
                    type="checkbox"
                    name="is_admin"
                    value="true"
                    defaultChecked={defaultChecked}
                    disabled={disabled}
                    className="size-4"
                />
                Administrador
            </label>
            {hint && <p className="text-xs text-zinc-500">{hint}</p>}
        </div>
    );
}
