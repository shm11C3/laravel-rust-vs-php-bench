<?php

namespace App\Jobs;

use App\Mail\ImportFinishedMail;
use App\Models\Project;
use App\Models\User;
use App\Services\TaskBoard;
use App\Support\TaskImport;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Storage;
use Illuminate\Validation\ValidationException;

/**
 * Creates a task in the project's first column for every valid row of an uploaded CSV, then
 * mails the requester how many were created and what was wrong with the rest.
 *
 * @phpstan-import-type ImportedRow from TaskImport
 * @phpstan-import-type ImportError from TaskImport
 */
class ImportTasks implements ShouldQueue
{
    use Queueable;

    /**
     * @param  string  $path  the uploaded file on the local disk; removed once imported
     */
    public function __construct(public Project $project, public User $requester, public string $path) {}

    public function handle(TaskBoard $board): void
    {
        $assignees = $this->project->assignees()->get(['id', 'email'])
            ->mapWithKeys(fn (User $user) => [mb_strtolower($user->email) => $user->id])
            ->all();

        ['rows' => $rows, 'errors' => $errors] = TaskImport::parse((string) Storage::disk('local')->get($this->path), $assignees);

        $created = 0;

        foreach ($rows as $row) {
            try {
                $this->createTask($board, $row);
                $created++;
            } catch (ValidationException $exception) {
                $errors[] = ['line' => $row['line'], 'message' => $exception->validator->errors()->first()];
            }
        }

        usort($errors, fn (array $a, array $b) => $a['line'] <=> $b['line']);

        Storage::disk('local')->delete($this->path);

        Mail::to($this->requester)->send(new ImportFinishedMail($this->project, $created, $errors));
    }

    /**
     * Labels the project doesn't have yet are created, and dropped again if the task can't be
     * (when the first column is at its WIP limit).
     *
     * @param  ImportedRow  $row
     */
    private function createTask(TaskBoard $board, array $row): void
    {
        DB::transaction(function () use ($board, $row) {
            $board->create($this->project, $this->requester, $row['attributes'], $this->labelIds($row['labels']));
        });
    }

    /**
     * @param  list<string>  $names
     * @return list<int>
     */
    private function labelIds(array $names): array
    {
        return array_map(
            fn (string $name) => $this->project->labels()
                ->firstOrCreate(['name' => $name], ['color' => TaskImport::DEFAULT_LABEL_COLOR])
                ->id,
            $names,
        );
    }
}
