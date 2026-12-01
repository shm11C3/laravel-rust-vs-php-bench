import Form from './Form';
import type { __Model__ } from './types';

export default function Edit({ __model__ }: { __model__: __Model__ }) {
    return (
        <main className="mx-auto max-w-2xl p-8">
            <h1 className="text-2xl font-semibold">Edit __model__</h1>
            <Form __model__={__model__} />
        </main>
    );
}
