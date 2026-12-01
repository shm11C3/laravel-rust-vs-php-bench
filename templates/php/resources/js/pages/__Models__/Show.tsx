import { Link } from '@inertiajs/react';

import type { __Model__ } from './types';

export default function Show({ __model__ }: { __model__: __Model__ }) {
    return (
        <main className="mx-auto max-w-2xl p-8">
            <h1 className="text-2xl font-semibold">{__model__.title}</h1>
            <p>{__model__.body}</p>
            <Link href={`/__models__/${__model__.id}/edit`}>Edit</Link>
            <Link href={`/__models__/${__model__.id}`} method="delete" as="button">
                Delete
            </Link>
        </main>
    );
}
