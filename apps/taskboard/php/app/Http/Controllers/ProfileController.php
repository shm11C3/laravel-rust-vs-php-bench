<?php

namespace App\Http\Controllers;

use App\Http\Requests\UpdateProfileRequest;
use DateTimeZone;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;

class ProfileController extends Controller
{
    public function edit(Request $request): Response
    {
        return Inertia::render('Profile/Edit', [
            'user' => $request->user()->only(['id', 'name', 'email', 'timezone', 'email_verified_at']),
            'timezones' => DateTimeZone::listIdentifiers(),
        ]);
    }

    /**
     * A new email address has to be verified again.
     */
    public function update(UpdateProfileRequest $request): RedirectResponse
    {
        $user = $request->user();
        $user->fill($request->validated());

        if ($emailChanged = $user->isDirty('email')) {
            $user->email_verified_at = null;
        }

        $user->save();

        if ($emailChanged) {
            $user->sendEmailVerificationNotification();
        }

        return redirect()->route('profile.edit')->with('success', 'Profile updated.');
    }

    /**
     * Deletes the account. The last owner of an organization has to hand it over first.
     */
    public function destroy(Request $request): RedirectResponse
    {
        $request->validate([
            'password' => ['required', 'string', 'current_password'],
        ]);

        $user = $request->user();

        if ($user->isSoleOwner()) {
            throw ValidationException::withMessages([
                'account' => 'Transfer ownership of your organizations before deleting your account.',
            ]);
        }

        Auth::guard('web')->logout();

        DB::transaction(function () use ($user) {
            $user->memberships()->get()->each->revoke();
            $user->assignedTasks()->update(['assignee_id' => null]);
            $user->delete();
        });

        $request->session()->invalidate();
        $request->session()->regenerateToken();

        return redirect()->route('login')->with('success', 'Your account has been deleted.');
    }
}
