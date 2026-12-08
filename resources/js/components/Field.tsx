interface Props {
    label: string;
    name: string;
    type?: string;
    error?: string;
    autoComplete?: string;
    defaultValue?: string;
    hint?: string;
    multiline?: boolean;
}

const inputClass =
    'rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm outline-none focus:border-zinc-900 focus:ring-2 focus:ring-zinc-900/10 aria-invalid:border-red-500';

export function Field({ label, name, type = 'text', error, autoComplete, defaultValue, hint, multiline }: Props) {
    const shared = {
        id: name,
        name,
        defaultValue,
        'aria-invalid': error ? true : undefined,
        className: inputClass,
    };

    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor={name} className="text-sm font-medium text-zinc-700">
                {label}
            </label>
            {multiline ? (
                <textarea rows={10} {...shared} />
            ) : (
                <input type={type} autoComplete={autoComplete} {...shared} />
            )}
            {error ? (
                <p className="text-xs text-red-600">{error}</p>
            ) : (
                hint && <p className="text-xs text-zinc-500">{hint}</p>
            )}
        </div>
    );
}
