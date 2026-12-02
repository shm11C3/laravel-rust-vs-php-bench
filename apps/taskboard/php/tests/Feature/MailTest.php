<?php

namespace Tests\Feature;

use App\Mail\DueReminderMail;
use App\Mail\ExportReadyMail;
use App\Mail\ImportFinishedMail;
use App\Mail\MentionedMail;
use App\Mail\TaskAssignedMail;
use App\Mail\WeeklyDigestMail;
use App\Models\Comment;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use Carbon\CarbonImmutable;
use Illuminate\Mail\Attachment;
use Illuminate\Support\Facades\Storage;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class MailTest extends TestCase
{
    private Project $project;

    private Task $task;

    protected function setUp(): void
    {
        parent::setUp();

        $this->project = $this->projectIn(Organization::factory()->create(), ['key' => 'WEB', 'name' => 'Website']);
        $this->task = $this->taskIn($this->project, ['title' => 'Fix login', 'due_on' => '2026-12-03']);
    }

    #[Test]
    public function task_assigned_mail(): void
    {
        $mail = new TaskAssignedMail($this->task, User::factory()->create(['name' => 'Ada']));

        $mail->assertHasSubject("Ada assigned you to WEB-{$this->task->number}");
        $mail->assertSeeInHtml('Fix login');
        $mail->assertSeeInHtml("/tasks/{$this->task->id}");
    }

    #[Test]
    public function mentioned_mail(): void
    {
        $author = User::factory()->create(['name' => 'Ada']);
        $comment = Comment::factory()->for($this->task)->for($author, 'author')->create(['body' => '@bob please review']);

        $mail = new MentionedMail($comment);

        $mail->assertHasSubject("Ada mentioned you on WEB-{$this->task->number}");
        $mail->assertSeeInHtml('@bob please review');
    }

    #[Test]
    public function due_reminder_mail(): void
    {
        $mail = new DueReminderMail($this->task);

        $mail->assertHasSubject("WEB-{$this->task->number} is due tomorrow");
        $mail->assertSeeInHtml('Thu, Dec 3, 2026');
    }

    #[Test]
    public function weekly_digest_mail(): void
    {
        $mail = new WeeklyDigestMail(CarbonImmutable::parse('2026-11-30'), 150, [['key' => 'WEB', 'name' => 'Website', 'minutes' => 150]]);

        $mail->assertHasSubject('Your week on Taskboard: 2h 30m');
        $mail->assertSeeInHtml('WEB Website');
        $mail->assertSeeInHtml('Sun, Dec 6, 2026');
    }

    #[Test]
    public function export_ready_mail(): void
    {
        Storage::fake('local');
        Storage::disk('local')->put('exports/WEB-20261202101112.csv', "key\n");

        $mail = new ExportReadyMail($this->project, 'exports/WEB-20261202101112.csv');

        $mail->assertHasSubject('Your WEB task export is ready');
        $mail->assertSeeInHtml('WEB-20261202101112.csv');
        $mail->assertHasAttachment(Attachment::fromStorageDisk('local', 'exports/WEB-20261202101112.csv')->as('WEB-20261202101112.csv')->withMime('text/csv'));
    }

    #[Test]
    public function import_finished_mail(): void
    {
        $mail = new ImportFinishedMail($this->project, 2, [['line' => 3, 'message' => 'The title is required.']]);

        $mail->assertHasSubject('Your WEB task import finished');
        $mail->assertSeeInHtml('2 tasks were added to Website.');
        $mail->assertSeeInHtml('The title is required.');
        $mail->assertSeeInHtml("/projects/{$this->project->id}/tasks");
    }

    #[Test]
    public function import_finished_mail_without_problems(): void
    {
        $mail = new ImportFinishedMail($this->project, 1, []);

        $mail->assertSeeInHtml('1 task was added to Website.');
        $mail->assertDontSeeInHtml('skipped');
    }
}
