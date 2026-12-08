interface Props {
    name: string;
    size?: 'sm' | 'md' | 'lg';
}

const sizes = {
    sm: 'size-6 text-[10px]',
    md: 'size-8 text-xs',
    lg: 'size-14 text-lg',
};

export function Avatar({ name, size = 'md' }: Props) {
    const initials = name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase())
        .join('');

    return (
        <span
            className={`flex shrink-0 items-center justify-center rounded-full bg-zinc-900 font-medium text-white ${sizes[size]}`}
        >
            {initials}
        </span>
    );
}
