<?php

namespace App\Http\Controllers;

use App\Events\MemberJoined;
use App\Http\Requests\StoreInvitationAcceptanceRequest;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\DB;

class InvitationAcceptanceController extends Controller
{
    public function store(StoreInvitationAcceptanceRequest $request): RedirectResponse
    {
        $invitation = $request->invitation();

        $membership = DB::transaction(function () use ($request, $invitation) {
            $invitation->update(['accepted_at' => now()]);

            return $invitation->organization->memberships()->create([
                'user_id' => $request->user()->id,
                'role' => $invitation->role,
            ]);
        });

        MemberJoined::dispatch($membership);

        return redirect()
            ->route('organizations.show', $invitation->organization_id)
            ->with('success', "Welcome to {$invitation->organization->name}!");
    }
}
