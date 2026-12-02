<?php

namespace App\Jobs;

use App\Mail\WeeklyDigestMail;
use App\Models\Project;
use App\Models\TimeEntry;
use App\Models\User;
use App\Support\TimeReport;
use Carbon\CarbonImmutable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Mail;
use stdClass;

/**
 * Mails everyone who logged time last week (Monday to Sunday, UTC) their total and their
 * total per project.
 */
class SendWeeklyDigests implements ShouldQueue
{
    use Queueable;

    public function handle(): void
    {
        $weekStart = TimeReport::weekStart(CarbonImmutable::now('UTC')->subWeek());

        $totals = TimeEntry::query()
            ->toBase()
            ->join('tasks', 'tasks.id', '=', 'time_entries.task_id')
            ->whereBetween('time_entries.spent_on', [$weekStart->toDateString(), $weekStart->addDays(6)->toDateString()])
            ->groupBy('time_entries.user_id', 'tasks.project_id')
            ->select('time_entries.user_id', 'tasks.project_id')
            ->selectRaw('sum(time_entries.minutes) as minutes')
            ->get();

        $users = User::query()->findMany($totals->pluck('user_id')->unique())->keyBy('id');
        $projects = Project::query()->findMany($totals->pluck('project_id')->unique())->keyBy('id');

        foreach ($totals->groupBy('user_id') as $userId => $rows) {
            $byProject = $this->byProject($rows, $projects);

            Mail::to($users[$userId])->send(new WeeklyDigestMail($weekStart, array_sum(array_column($byProject, 'minutes')), $byProject));
        }
    }

    /**
     * @param  Collection<int, stdClass>  $rows  per-project sums (project_id, minutes)
     * @param  Collection<int, Project>  $projects
     * @return list<array{key: string, name: string, minutes: int}> most minutes first, then by name
     */
    private function byProject(Collection $rows, Collection $projects): array
    {
        return $rows
            ->map(fn (stdClass $row) => [
                'key' => $projects[$row->project_id]->key,
                'name' => $projects[$row->project_id]->name,
                'minutes' => (int) $row->minutes,
            ])
            ->sortBy([['minutes', 'desc'], ['name', 'asc']])
            ->values()
            ->all();
    }
}
