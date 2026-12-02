<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreAutomationRuleRequest;
use App\Http\Requests\UpdateAutomationRuleRequest;
use App\Models\AutomationRule;
use App\Models\Column;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class AutomationRuleController extends Controller
{
    public function index(Organization $organization): Response
    {
        Gate::authorize('viewAny', [AutomationRule::class, $organization]);

        $projects = $organization->projects()
            ->with(['columns', 'labels' => fn ($query) => $query->orderBy('name')])
            ->orderBy('name')
            ->get();

        return Inertia::render('AutomationRules/Index', [
            'organization' => $organization,
            'rules' => $organization->automationRules()->with('project:id,name')->orderBy('id')->get(),
            'projects' => $projects->map(fn (Project $project) => [
                'id' => $project->id,
                'name' => $project->name,
                'columns' => $project->columns->map(fn (Column $column) => $column->only(['id', 'name'])),
                'labels' => $project->labels->map(fn (Label $label) => $label->toRef()),
            ]),
            'members' => $organization->members()->orderBy('name')->get()->map(fn (User $user) => $user->toRef()),
        ]);
    }

    public function store(StoreAutomationRuleRequest $request, Organization $organization): RedirectResponse
    {
        $rule = $organization->automationRules()->create($request->rule());
        $rule->audit('created', ['name' => $rule->name]);

        return redirect()->route('organizations.automation-rules.index', $organization)->with('success', 'Rule created.');
    }

    public function update(UpdateAutomationRuleRequest $request, AutomationRule $automationRule): RedirectResponse
    {
        $automationRule->fill($request->rule());
        $changes = $automationRule->pendingChanges();
        $automationRule->save();

        if ($changes !== []) {
            $automationRule->audit('updated', ['name' => $automationRule->name, ...$changes]);
        }

        return redirect()->route('organizations.automation-rules.index', $automationRule->organization_id)->with('success', 'Rule updated.');
    }

    public function destroy(AutomationRule $automationRule): RedirectResponse
    {
        Gate::authorize('delete', $automationRule);

        $automationRule->delete();
        $automationRule->audit('deleted', ['name' => $automationRule->name]);

        return redirect()->route('organizations.automation-rules.index', $automationRule->organization_id)->with('success', 'Rule deleted.');
    }
}
