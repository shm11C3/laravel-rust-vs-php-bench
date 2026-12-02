<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreExportRequest;
use App\Jobs\ExportTasks;
use App\Models\Project;
use Illuminate\Http\RedirectResponse;

class ExportController extends Controller
{
    public function store(StoreExportRequest $request, Project $project): RedirectResponse
    {
        ExportTasks::dispatch($project, $request->user(), $request->status());

        return redirect()->route('projects.tasks.index', $project)
            ->with('success', "Export started. We'll email you the CSV when it's ready.");
    }
}
