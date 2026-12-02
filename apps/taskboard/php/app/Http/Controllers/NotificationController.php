<?php

namespace App\Http\Controllers;

use App\Http\Resources\NotificationResource;
use App\Models\UserNotification;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

class NotificationController extends Controller
{
    public function index(Request $request): Response
    {
        $notifications = $request->user()->notifications()
            ->with('task.project:id,key')
            ->orderByRaw('read_at is not null')
            ->latest()
            ->latest('id')
            ->paginate(30)
            ->through(fn (UserNotification $notification) => (new NotificationResource($notification))->resolve($request));

        return Inertia::render('Notifications/Index', [
            'notifications' => $notifications,
        ]);
    }
}
