<?php

namespace App\Http\Controllers;

use App\Enums\Plan;
use App\Enums\Role;
use App\Http\Requests\StoreOrganizationRequest;
use App\Http\Requests\UpdateOrganizationRequest;
use App\Models\Membership;
use App\Models\Organization;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class OrganizationController extends Controller
{
    public function index(Request $request): Response
    {
        $organizations = $request->user()->memberships()
            ->with('organization')
            ->get()
            ->sortBy('organization.name', SORT_NATURAL | SORT_FLAG_CASE)
            ->map(fn (Membership $membership) => [...$membership->organization->toArray(), 'role' => $membership->role])
            ->values();

        return Inertia::render('Organizations/Index', [
            'organizations' => $organizations,
        ]);
    }

    public function create(): Response
    {
        Gate::authorize('create', Organization::class);

        return Inertia::render('Organizations/Create');
    }

    public function store(StoreOrganizationRequest $request): RedirectResponse
    {
        $organization = DB::transaction(function () use ($request) {
            $organization = Organization::create([
                'name' => $request->validated('name'),
                'slug' => Organization::uniqueSlugFor($request->validated('name')),
                'plan' => $request->validated('plan') ?? Plan::Free,
            ]);

            $organization->memberships()->create([
                'user_id' => $request->user()->id,
                'role' => Role::Owner,
            ]);

            return $organization;
        });

        return redirect()->route('organizations.show', $organization)->with('success', 'Organization created.');
    }

    public function show(Request $request, Organization $organization): Response
    {
        Gate::authorize('view', $organization);

        $projects = $organization->projects()
            ->visibleTo($request->user())
            ->archived(false)
            ->withOpenTasksCount()
            ->orderBy('name')
            ->get();

        return Inertia::render('Organizations/Show', [
            'organization' => $organization,
            'role' => $request->user()->roleIn($organization),
            'projects' => $projects,
            'members_count' => $organization->memberships()->count(),
            'usage' => $organization->usage(),
        ]);
    }

    public function edit(Organization $organization): Response
    {
        Gate::authorize('update', $organization);

        return Inertia::render('Organizations/Edit', [
            'organization' => $organization,
        ]);
    }

    public function update(UpdateOrganizationRequest $request, Organization $organization): RedirectResponse
    {
        $organization->fill($request->validated());
        $changes = $organization->pendingChanges();
        $organization->save();

        if ($changes !== []) {
            $organization->audit('updated', $changes);
        }

        return redirect()->route('organizations.show', $organization)->with('success', 'Organization updated.');
    }

    public function destroy(Organization $organization): RedirectResponse
    {
        Gate::authorize('delete', $organization);

        $organization->delete();

        return redirect()->route('organizations.index')->with('success', 'Organization deleted.');
    }
}
