<?php

namespace App\Http\Controllers;

use App\Http\Requests\ShowCycleTimeReportRequest;
use App\Models\Organization;
use App\Models\Task;
use App\Support\CycleTime;
use Inertia\Inertia;
use Inertia\Response;

class CycleTimeReportController extends Controller
{
    /**
     * Tasks (subtasks included) of any project in the organization, completed within the
     * period by their UTC completion date.
     */
    public function show(ShowCycleTimeReportRequest $request, Organization $organization): Response
    {
        $from = $request->from();
        $to = $request->to();
        $projectId = $request->projectId();

        $completions = Task::query()
            ->whereIn('project_id', $organization->projects()->select('id'))
            ->when($projectId, fn ($query, int $id) => $query->where('project_id', $id))
            ->whereBetween('completed_at', [$from->startOfDay(), $to->endOfDay()])
            ->get(['created_at', 'completed_at'])
            ->map(fn (Task $task) => [
                'completed_on' => $task->completed_at->toDateString(),
                'hours' => CycleTime::hours($task->created_at, $task->completed_at),
            ])
            ->all();

        return Inertia::render('Reports/CycleTime', [
            'organization' => $organization,
            'from' => $from->toDateString(),
            'to' => $to->toDateString(),
            'project_id' => $projectId,
            'weeks' => collect(CycleTime::byWeek($completions, $from, $to))
                ->map(fn (array $summary, string $week) => ['week_start' => $week, ...$summary])
                ->values(),
            'overall' => CycleTime::summarize(array_column($completions, 'hours')),
            'projects' => $organization->projects()->orderBy('name')->get(['id', 'key', 'name']),
        ]);
    }
}
