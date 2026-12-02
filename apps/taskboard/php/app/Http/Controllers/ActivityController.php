<?php

namespace App\Http\Controllers;

use App\Http\Resources\ActivityResource;
use App\Models\Activity;
use App\Models\Project;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class ActivityController extends Controller
{
    public function index(Request $request, Project $project): Response
    {
        Gate::authorize('view', $project);

        $activities = $project->activities()
            ->with(['user:id,name', 'task.project:id,key'])
            ->latest()
            ->latest('id')
            ->paginate(30)
            ->through(fn (Activity $activity) => (new ActivityResource($activity))->resolve($request));

        return Inertia::render('Activities/Index', [
            'project' => $project,
            'activities' => $activities,
        ]);
    }
}
