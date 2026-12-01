import { Link } from '@inertiajs/react';

import type { __Model__ } from './types';

export default function Index({ __models__ }: { __models__: __Model__[] }) {
    return (
        <main className="mx-auto max-w-2xl p-8">
            <h1 className="text-2xl font-semibold">__Models__</h1>
            <Link href="/__models__/create">New __model__</Link>
            <ul>
                {__models__.map((__model__) => (
                    <li key={__model__.id}>
                        <Link href={`/__models__/${__model__.id}`}>{__model__.title}</Link>
                    </li>
                ))}
            </ul>
        </main>
    );
}
