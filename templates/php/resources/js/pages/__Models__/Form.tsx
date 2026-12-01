import { Form as InertiaForm } from '@inertiajs/react';

import type { __Model__ } from './types';

export default function Form({ __model__ }: { __model__?: __Model__ }) {
    return (
        <InertiaForm
            action={__model__ ? `/__models__/${__model__.id}` : '/__models__'}
            method={__model__ ? 'put' : '__model__'}
            className="flex flex-col gap-2"
        >
            {({ errors }) => (
                <>
                    <input name="title" defaultValue={__model__?.title} />
                    {errors.title && <p>{errors.title}</p>}
                    <textarea name="body" defaultValue={__model__?.body} />
                    {errors.body && <p>{errors.body}</p>}
                    <button type="submit">Save</button>
                </>
            )}
        </InertiaForm>
    );
}
