<?php

namespace App\Http\Controllers;

use App\Http\Requests\UpdateMembershipRequest;
use App\Models\Membership;
use App\Models\Organization;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;

class MembershipController extends Controller
{
    public function index(Request $request, Organization $organization): Response
    {
        Gate::authorize('viewAny', [Membership::class, $organization]);

        $memberships = $organization->memberships()
            ->with('user:id,name,email')
            ->orderBy('id')
            ->get()
            ->map(fn (Membership $membership) => [
                'id' => $membership->id,
                'role' => $membership->role,
                'user' => $membership->user->only(['id', 'name', 'email']),
                'created_at' => $membership->created_at,
            ]);

        return Inertia::render('Memberships/Index', [
            'organization' => $organization,
            'memberships' => $memberships,
            'can_manage' => $request->user()->can('update', $organization),
        ]);
    }

    public function update(UpdateMembershipRequest $request, Membership $membership): RedirectResponse
    {
        $previousRole = $membership->role;
        $membership->update($request->validated());

        if ($membership->role !== $previousRole) {
            $membership->audit('role_changed', ['role' => [$previousRole, $membership->role], 'user_id' => $membership->user_id]);
        }

        return redirect()
            ->route('organizations.memberships.index', $membership->organization_id)
            ->with('success', 'Role updated.');
    }

    public function destroy(Request $request, Membership $membership): RedirectResponse
    {
        Gate::authorize('delete', $membership);

        if ($membership->isLastOwner()) {
            throw ValidationException::withMessages([
                'membership' => 'The last owner cannot leave the organization.',
            ]);
        }

        DB::transaction(function () use ($membership) {
            $membership->revoke();
            $membership->audit('removed', ['user_id' => $membership->user_id, 'role' => $membership->role]);
        });

        if ($membership->user_id === $request->user()->id) {
            return redirect()->route('organizations.index')->with('success', 'You left the organization.');
        }

        return redirect()
            ->route('organizations.memberships.index', $membership->organization_id)
            ->with('success', 'Member removed.');
    }
}
