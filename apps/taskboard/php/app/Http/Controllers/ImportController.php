<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreImportRequest;
use App\Jobs\ImportTasks;
use App\Models\Project;
use Illuminate\Http\RedirectResponse;

class ImportController extends Controller
{
    public function store(StoreImportRequest $request, Project $project): RedirectResponse
    {
        $path = $request->file('file')->store('imports', 'local');

        ImportTasks::dispatch($project, $request->user(), $path);

        return redirect()->route('projects.tasks.index', $project)
            ->with('success', "Import started. We'll email you when it's done.");
    }
}
