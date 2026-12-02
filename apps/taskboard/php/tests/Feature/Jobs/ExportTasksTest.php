<?php

namespace Tests\Feature\Jobs;

use App\Enums\Priority;
use App\Jobs\ExportTasks;
use App\Mail\ExportReadyMail;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Illuminate\Mail\Attachment;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Storage;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ExportTasksTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $requester;

    protected function setUp(): void
    {
        parent::setUp();

        Storage::fake('local');
        Mail::fake();
        Carbon::setTestNow('2026-12-02 10:11:12');
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB']);
        $this->requester = $this->memberOf($this->organization);

        $ada = User::factory()->create(['name' => 'Ada']);
        $open = $this->taskIn($this->project, [
            'title' => 'Fix login, "quickly"',
            'priority' => Priority::High,
            'assignee_id' => $ada->id,
            'due_on' => '2026-12-24',
            'estimate_minutes' => 90,
        ]);
        $open->labels()->attach([
            Label::factory()->for($this->project)->create(['name' => 'ui'])->id,
            Label::factory()->for($this->project)->create(['name' => 'bug'])->id,
        ]);
        $this->taskIn($this->project, ['title' => 'Write docs', 'completed_at' => '2026-12-01 09:30:00'], $this->project->columns()->where('is_done', true)->first());
        $this->taskIn($this->projectIn($this->organization), ['title' => 'Elsewhere']);
    }

    #[Test]
    public function it_writes_every_task_to_a_csv_and_mails_it(): void
    {
        (new ExportTasks($this->project, $this->requester, 'all'))->handle();

        $path = 'exports/WEB-20261202101112.csv';
        Storage::disk('local')->assertExists($path);
        $this->assertSame(
            "key,title,column,priority,assignee,due_on,estimate_minutes,completed_at,labels\n"
            ."WEB-1,\"Fix login, \"\"quickly\"\"\",To Do,high,Ada,2026-12-24,90,,bug;ui\n"
            ."WEB-2,Write docs,Done,none,,,,2026-12-01T09:30:00Z,\n",
            Storage::disk('local')->get($path),
        );
        Mail::assertSent(ExportReadyMail::class, fn (ExportReadyMail $mail) => $mail->hasTo($this->requester->email)
            && $mail->project->is($this->project)
            && $mail->path === $path
            && $mail->hasAttachment(Attachment::fromStorageDisk('local', $path)->as('WEB-20261202101112.csv')->withMime('text/csv')));
    }

    #[Test]
    public function it_can_export_only_open_or_done_tasks(): void
    {
        (new ExportTasks($this->project, $this->requester, 'open'))->handle();
        $this->assertStringNotContainsString('Write docs', Storage::disk('local')->get('exports/WEB-20261202101112.csv'));

        Carbon::setTestNow('2026-12-02 10:11:13');
        (new ExportTasks($this->project, $this->requester, 'done'))->handle();
        $done = Storage::disk('local')->get('exports/WEB-20261202101113.csv');
        $this->assertStringContainsString('Write docs', $done);
        $this->assertStringNotContainsString('Fix login', $done);
    }
}
