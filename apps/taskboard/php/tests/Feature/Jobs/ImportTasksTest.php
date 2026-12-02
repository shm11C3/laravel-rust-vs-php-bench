<?php

namespace Tests\Feature\Jobs;

use App\Enums\Priority;
use App\Enums\Role;
use App\Events\TaskAssigned;
use App\Events\TaskCreated;
use App\Jobs\ImportTasks;
use App\Mail\ImportFinishedMail;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Storage;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ImportTasksTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $requester;

    protected function setUp(): void
    {
        parent::setUp();

        Mail::fake();
        Storage::fake('local');
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->requester = $this->memberOf($this->organization);
    }

    #[Test]
    public function valid_rows_become_tasks_in_the_first_column(): void
    {
        Event::fake([TaskCreated::class, TaskAssigned::class]);
        $assignee = $this->memberOf($this->organization, attributes: ['email' => 'ada@example.com']);
        $existing = Label::factory()->for($this->project)->create(['name' => 'bug', 'color' => '#ff0000']);
        $earlier = $this->taskIn($this->project);

        $this->import("title,priority,assignee_email,due_on,estimate_minutes,labels,description\n"
            ."Fix login,high,ADA@example.com,2026-12-24,90,bug;ui,Users can't sign in\n"
            ."Write docs,,,,,,\n");

        $tasks = Task::query()->whereKeyNot($earlier->id)->orderBy('number')->get();
        $this->assertCount(2, $tasks);

        [$fix, $docs] = $tasks;
        $this->assertSame('Fix login', $fix->title);
        $this->assertSame(Priority::High, $fix->priority);
        $this->assertSame($assignee->id, $fix->assignee_id);
        $this->assertSame('2026-12-24', $fix->due_on->toDateString());
        $this->assertSame(90, $fix->estimate_minutes);
        $this->assertSame("Users can't sign in", $fix->description);
        $this->assertSame($this->requester->id, $fix->reporter_id);
        $this->assertSame($this->project->columns()->firstOrFail()->id, $fix->column_id);
        $this->assertSame([1, 2], [$fix->position, $docs->position]);
        $this->assertSame($fix->number + 1, $docs->number);

        $ui = Label::query()->where('name', 'ui')->sole();
        $this->assertSame($this->project->id, $ui->project_id);
        $this->assertSame('#64748B', $ui->color);
        $this->assertSame(['bug', 'ui'], $fix->labels->pluck('name')->all());
        $this->assertSame('#ff0000', $existing->fresh()->color);

        Event::assertDispatchedTimes(TaskCreated::class, 2);
        Event::assertDispatched(TaskAssigned::class, fn (TaskAssigned $event) => $event->task->is($fix));
        Mail::assertSent(ImportFinishedMail::class, fn (ImportFinishedMail $mail) => $mail->hasTo($this->requester->email)
            && $mail->created === 2
            && $mail->problems === []);
    }

    #[Test]
    public function invalid_rows_are_reported_and_skipped(): void
    {
        $guest = $this->memberOf($this->organization, Role::Guest, ['email' => 'guest@example.com']);

        $this->import("title,assignee_email,priority\nGood,,\n,,low\nAssigned to a guest,{$guest->email},\nBad priority,,asap\n");

        $this->assertSame(['Good'], Task::query()->pluck('title')->all());
        Mail::assertSent(ImportFinishedMail::class, fn (ImportFinishedMail $mail) => $mail->created === 1 && $mail->problems === [
            ['line' => 3, 'message' => 'The title is required.'],
            ['line' => 4, 'message' => 'No one who can be assigned tasks has the email guest@example.com.'],
            ['line' => 5, 'message' => 'The priority must be one of none, low, medium, high, urgent.'],
        ]);
    }

    #[Test]
    public function rows_over_the_wip_limit_fail_without_leaving_new_labels_behind(): void
    {
        $this->project->columns()->firstOrFail()->update(['wip_limit' => 1]);

        $this->import("title,labels\nFirst,\nSecond,fresh\n");

        $this->assertSame(['First'], Task::query()->pluck('title')->all());
        $this->assertSame(0, Label::query()->where('name', 'fresh')->count());
        Mail::assertSent(ImportFinishedMail::class, fn (ImportFinishedMail $mail) => $mail->created === 1
            && $mail->problems === [['line' => 3, 'message' => 'This column has reached its WIP limit.']]);
    }

    #[Test]
    public function a_file_without_a_title_column_creates_nothing(): void
    {
        $this->import("name\nFix login\n");

        $this->assertSame(0, Task::count());
        Mail::assertSent(ImportFinishedMail::class, fn (ImportFinishedMail $mail) => $mail->created === 0
            && $mail->problems === [['line' => 1, 'message' => 'The title column is missing.']]);
    }

    #[Test]
    public function the_uploaded_file_is_removed_afterwards(): void
    {
        $path = $this->import("title\nFix login\n");

        Storage::disk('local')->assertMissing($path);
    }

    private function import(string $csv): string
    {
        $path = 'imports/upload.csv';
        Storage::disk('local')->put($path, $csv);

        ImportTasks::dispatchSync($this->project, $this->requester, $path);

        return $path;
    }
}
