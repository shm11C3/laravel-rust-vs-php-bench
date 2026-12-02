<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreInvitationRequest;
use App\Mail\InvitationMail;
use App\Models\Invitation;
use App\Models\Organization;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Str;
use Inertia\Inertia;
use Inertia\Response;

class InvitationController extends Controller
{
    public function index(Organization $organization): Response
    {
        Gate::authorize('viewAny', [Invitation::class, $organization]);

        $invitations = $organization->invitations()
            ->pending()
            ->with('inviter:id,name')
            ->latest('id')
            ->get()
            ->map(fn (Invitation $invitation) => [
                'id' => $invitation->id,
                'email' => $invitation->email,
                'role' => $invitation->role,
                'expires_at' => $invitation->expires_at,
                'inviter' => $invitation->inviter->toRef(),
            ]);

        return Inertia::render('Invitations/Index', [
            'organization' => $organization,
            'invitations' => $invitations,
        ]);
    }

    public function store(StoreInvitationRequest $request, Organization $organization): RedirectResponse
    {
        $invitation = DB::transaction(function () use ($request, $organization) {
            $organization->invitations()
                ->forEmail($request->validated('email'))
                ->whereNull('accepted_at')
                ->delete();

            $invitation = $organization->invitations()->create([
                'email' => $request->validated('email'),
                'role' => $request->validated('role'),
                'token' => Str::random(40),
                'invited_by_id' => $request->user()->id,
                'expires_at' => now()->addDays(Invitation::LIFETIME_DAYS),
            ]);

            $invitation->audit('created', ['email' => $invitation->email, 'role' => $invitation->role]);

            return $invitation;
        });

        Mail::to($invitation->email)->send(new InvitationMail($invitation));

        return redirect()
            ->route('organizations.invitations.index', $organization)
            ->with('success', 'Invitation sent.');
    }

    public function show(Invitation $invitation): Response
    {
        return Inertia::render('Invitations/Show', [
            'invitation' => [
                'email' => $invitation->email,
                'role' => $invitation->role,
                'expires_at' => $invitation->expires_at,
                'organization' => $invitation->organization->only(['id', 'name']),
            ],
        ]);
    }

    public function destroy(Invitation $invitation): RedirectResponse
    {
        Gate::authorize('delete', $invitation);

        DB::transaction(function () use ($invitation) {
            $invitation->delete();
            $invitation->audit('revoked', ['email' => $invitation->email, 'role' => $invitation->role]);
        });

        return redirect()
            ->route('organizations.invitations.index', $invitation->organization_id)
            ->with('success', 'Invitation revoked.');
    }
}
