<?php

namespace App\Http\Controllers\Api\V1;

use App\Http\Controllers\Controller;
use App\Models\Column;
use App\Models\Label;
use App\Models\Project;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Pagination\LengthAwarePaginator;
use Illuminate\Support\Facades\Gate;

class ProjectController extends Controller
{
    /**
     * Unarchived projects the token's owner can see, across all their organizations.
     *
     * @return LengthAwarePaginator<int, Project>
     */
    public function index(Request $request): LengthAwarePaginator
    {
        return Project::query()
            ->visibleTo($request->user())
            ->archived(false)
            ->orderBy('id')
            ->paginate(25);
    }

    public function show(Project $project): JsonResponse
    {
        Gate::authorize('view', $project);

        return response()->json([
            'data' => [
                ...$project->toArray(),
                'columns' => $project->columns()->get()
                    ->map(fn (Column $column) => $column->only(['id', 'name', 'position', 'wip_limit', 'is_done'])),
                'labels' => $project->labels()->orderBy('name')->get()->map(fn (Label $label) => $label->toRef()),
            ],
        ]);
    }
}
