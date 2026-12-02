<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreCustomFieldRequest;
use App\Http\Requests\UpdateCustomFieldRequest;
use App\Models\CustomField;
use App\Models\Project;
use App\Support\Ordering;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class CustomFieldController extends Controller
{
    public function index(Project $project): Response
    {
        Gate::authorize('viewAny', [CustomField::class, $project]);

        return Inertia::render('CustomFields/Index', [
            'project' => $project,
            'fields' => $project->customFields()->get(),
        ]);
    }

    public function store(StoreCustomFieldRequest $request, Project $project): RedirectResponse
    {
        $project->customFields()->create([
            ...$request->field(),
            'position' => $project->customFields()->count(),
        ]);

        return redirect()->route('projects.custom-fields.index', $project)->with('success', 'Custom field added.');
    }

    /**
     * Values that used a removed option are dropped with it.
     */
    public function update(UpdateCustomFieldRequest $request, CustomField $customField): RedirectResponse
    {
        DB::transaction(function () use ($request, $customField) {
            $customField->update($request->field());

            if ($customField->options !== null) {
                $customField->values()->whereNotIn('value', $customField->options)->delete();
            }
        });

        return redirect()->route('projects.custom-fields.index', $customField->project_id)->with('success', 'Custom field updated.');
    }

    public function destroy(CustomField $customField): RedirectResponse
    {
        Gate::authorize('delete', $customField);

        DB::transaction(function () use ($customField) {
            $customField->delete();

            $remaining = $customField->project->customFields()->pluck('id')->all();
            CustomField::resequence(Ordering::without($remaining, $customField->id));
        });

        return redirect()->route('projects.custom-fields.index', $customField->project_id)->with('success', 'Custom field deleted.');
    }
}
