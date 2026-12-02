<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreProjectMemberRequest;
use App\Models\Project;
use App\Models\ProjectMember;
use App\Models\User;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class ProjectMemberController extends Controller
{
    public function index(Project $project): Response
    {
        Gate::authorize('viewAny', [ProjectMember::class, $project]);

        $members = $project->projectMembers()
            ->with('user:id,name,email')
            ->orderBy('id')
            ->get()
            ->map(fn (ProjectMember $member) => [
                'id' => $member->id,
                'user' => $member->user->only(['id', 'name', 'email']),
            ]);

        $candidates = $project->organization->members()
            ->whereNotIn('users.id', $project->projectMembers()->select('user_id'))
            ->orderBy('name')
            ->get(['users.id', 'users.name'])
            ->map(fn (User $user) => $user->toRef());

        return Inertia::render('ProjectMembers/Index', [
            'project' => $project,
            'members' => $members,
            'candidates' => $candidates,
        ]);
    }

    public function store(StoreProjectMemberRequest $request, Project $project): RedirectResponse
    {
        $project->projectMembers()->create($request->validated());

        return redirect()->route('projects.members.index', $project)->with('success', 'Member added.');
    }

    public function destroy(ProjectMember $projectMember): RedirectResponse
    {
        Gate::authorize('delete', $projectMember);

        $projectMember->delete();

        return redirect()
            ->route('projects.members.index', $projectMember->project_id)
            ->with('success', 'Member removed.');
    }
}
