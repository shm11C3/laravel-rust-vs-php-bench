<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreNotificationReadRequest;
use App\Models\UserNotification;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;

class NotificationReadController extends Controller
{
    /**
     * Marks one notification as read, or all of the user's unread ones when none is given.
     */
    public function store(StoreNotificationReadRequest $request): RedirectResponse
    {
        $id = $request->validated('notification_id');

        if ($id === null) {
            $request->user()->notifications()->unread()->update(['read_at' => now()]);

            return redirect()->route('notifications.index')->with('success', 'All notifications marked as read.');
        }

        $notification = UserNotification::query()->findOrFail($id);
        Gate::authorize('update', $notification);

        $notification->markRead();

        return redirect()->route('notifications.index')->with('success', 'Notification marked as read.');
    }

    public function destroy(UserNotification $notification): RedirectResponse
    {
        Gate::authorize('update', $notification);

        $notification->update(['read_at' => null]);

        return redirect()->route('notifications.index')->with('success', 'Notification marked as unread.');
    }
}
