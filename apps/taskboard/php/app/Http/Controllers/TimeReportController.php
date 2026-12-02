<?php

namespace App\Http\Controllers;

use App\Http\Requests\ShowTimeReportRequest;
use App\Models\Project;
use App\Models\TimeEntry;
use App\Models\User;
use App\Support\TimeReport;
use Inertia\Inertia;
use Inertia\Response;

class TimeReportController extends Controller
{
    public function show(ShowTimeReportRequest $request, Project $project): Response
    {
        $from = $request->from();
        $to = $request->to();

        $entries = TimeEntry::query()
            ->whereIn('task_id', $project->tasks()->select('id'))
            ->whereBetween('spent_on', [$from->toDateString(), $to->toDateString()])
            ->with('task.labels')
            ->get();

        $report = new TimeReport($entries->map(fn (TimeEntry $entry) => [
            'user_id' => $entry->user_id,
            'label_ids' => $entry->task->labels->modelKeys(),
            'spent_on' => $entry->spent_on->toDateString(),
            'minutes' => $entry->minutes,
        ])->all());

        $users = User::query()->findMany($entries->pluck('user_id')->unique())->keyBy('id');
        $labels = $project->labels()->get()->keyBy('id');

        return Inertia::render('TimeReports/Show', [
            'project' => $project,
            'from' => $from->toDateString(),
            'to' => $to->toDateString(),
            'total' => self::duration($report->total()),
            'by_user' => array_map(fn (array $row) => [
                'user' => $users[$row['id']]->toRef(),
                ...self::duration($row['minutes']),
            ], $report->byUser()),
            'by_label' => array_map(fn (array $row) => [
                'label' => $row['id'] === null ? null : $labels[$row['id']]->toRef(),
                ...self::duration($row['minutes']),
            ], $report->byLabel()),
            'by_week' => collect($report->byWeek($from, $to))
                ->map(fn (int $minutes, string $week) => ['week_start' => $week, ...self::duration($minutes)])
                ->values(),
        ]);
    }

    /**
     * @return array{minutes: int, formatted: string}
     */
    private static function duration(int $minutes): array
    {
        return ['minutes' => $minutes, 'formatted' => TimeReport::format($minutes)];
    }
}
