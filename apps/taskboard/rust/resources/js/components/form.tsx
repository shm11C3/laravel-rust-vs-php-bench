import type {
    ButtonHTMLAttributes,
    InputHTMLAttributes,
    ReactNode,
    SelectHTMLAttributes,
    TextareaHTMLAttributes,
} from 'react';

import { firstError } from '../lib/shared';

const control =
    'block w-full rounded-md border border-zinc-300 bg-white px-3 py-1.5 text-sm text-zinc-900 shadow-xs focus:border-zinc-500 focus:ring-2 focus:ring-zinc-200 focus:outline-none disabled:bg-zinc-100';

export function InputError({ message }: { message?: unknown }) {
    const text = firstError(message);
    return text ? <p className="mt-1 text-xs text-red-600">{text}</p> : null;
}

interface FieldProps {
    label: string;
    htmlFor?: string;
    error?: unknown;
    hint?: string;
    className?: string;
    children: ReactNode;
}

export function Field({ label, htmlFor, error, hint, className = '', children }: FieldProps) {
    return (
        <div className={className}>
            <label htmlFor={htmlFor} className="mb-1 block text-xs font-medium text-zinc-700">
                {label}
            </label>
            {children}
            {hint && <p className="mt-1 text-xs text-zinc-500">{hint}</p>}
            <InputError message={error} />
        </div>
    );
}

export function TextInput({ className = '', ...props }: InputHTMLAttributes<HTMLInputElement>) {
    return <input {...props} className={`${control} ${className}`} />;
}

export function TextArea({ className = '', ...props }: TextareaHTMLAttributes<HTMLTextAreaElement>) {
    return <textarea rows={4} {...props} className={`${control} ${className}`} />;
}

export function Select({ className = '', children, ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
    return (
        <select {...props} className={`${control} ${className}`}>
            {children}
        </select>
    );
}

interface CheckboxProps extends Omit<InputHTMLAttributes<HTMLInputElement>, 'type'> {
    label: ReactNode;
}

export function Checkbox({ label, className = '', ...props }: CheckboxProps) {
    return (
        <label className={`inline-flex items-center gap-2 text-sm text-zinc-700 ${className}`}>
            <input type="checkbox" {...props} className="size-4 rounded border-zinc-300" />
            {label}
        </label>
    );
}

type Variant = 'primary' | 'secondary' | 'danger' | 'ghost';

const variants: Record<Variant, string> = {
    primary: 'bg-zinc-900 text-white hover:bg-zinc-700',
    secondary: 'border border-zinc-300 bg-white text-zinc-800 hover:bg-zinc-50',
    danger: 'border border-red-200 bg-white text-red-700 hover:bg-red-50',
    ghost: 'text-zinc-600 hover:bg-zinc-100',
};

export const buttonClass = (variant: Variant = 'primary', size: 'sm' | 'md' = 'md') =>
    `inline-flex items-center justify-center gap-1.5 rounded-md font-medium transition disabled:cursor-not-allowed disabled:opacity-50 ${
        size === 'sm' ? 'px-2 py-1 text-xs' : 'px-3 py-1.5 text-sm'
    } ${variants[variant]}`;

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
    variant?: Variant;
    size?: 'sm' | 'md';
}

export function Button({ variant = 'primary', size = 'md', className = '', type = 'button', ...props }: ButtonProps) {
    return <button type={type} {...props} className={`${buttonClass(variant, size)} ${className}`} />;
}

/** Converts a select or number input value into the typed JSON the backends validate. */
export function numberOrNull(value: string): number | null {
    return value === '' ? null : Number(value);
}
