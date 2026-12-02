<?php

namespace App\Http\Middleware;

use Illuminate\Http\Request;
use Inertia\Middleware;

class HandleInertiaRequests extends Middleware
{
    /**
     * The root template that's loaded on the first page visit.
     *
     * @see https://inertiajs.com/server-side-setup#root-template
     *
     * @var string
     */
    protected $rootView = 'app';

    /**
     * Define the props that are shared by default.
     *
     * @see https://inertiajs.com/shared-data
     *
     * @return array<string, mixed>
     */
    public function share(Request $request): array
    {
        return [
            ...parent::share($request),
            'auth' => fn () => [
                'user' => $request->user()?->only(['id', 'name', 'email', 'timezone', 'email_verified_at']),
            ],
            'flash' => fn () => [
                'success' => $request->session()->get('success'),
                'token' => $request->session()->get('token'),
            ],
            'unread_notifications' => fn () => $request->user()?->notifications()->unread()->count() ?? 0,
        ];
    }
}
