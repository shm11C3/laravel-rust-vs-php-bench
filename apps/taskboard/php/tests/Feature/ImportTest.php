<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Jobs\ImportTasks;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Queue;
use Illuminate\Support\Facades\Storage;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ImportTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    protected function setUp(): void
    {
        parent::setUp();

        Queue::fake();
        Storage::fake('local');
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->post("/projects/{$this->project->id}/imports", ['file' => $this->csv()])->assertRedirect('/login');

        Queue::assertNothingPushed();
    }

    #[Test]
    public function members_can_queue_an_import(): void
    {
        $member = $this->memberOf($this->organization);

        $this->actingAs($member)
            ->post("/projects/{$this->project->id}/imports", ['file' => $this->csv()])
            ->assertRedirect("/projects/{$this->project->id}/tasks")
            ->assertSessionHas('success');

        Queue::assertPushed(ImportTasks::class, function (ImportTasks $job) use ($member) {
            return $job->project->is($this->project)
                && $job->requester->is($member)
                && str_starts_with($job->path, 'imports/')
                && Storage::disk('local')->get($job->path) === "title\nFix login\n";
        });
    }

    #[Test]
    public function text_files_are_accepted_too(): void
    {
        $this->actingAs($this->memberOf($this->organization))
            ->post("/projects/{$this->project->id}/imports", ['file' => UploadedFile::fake()->createWithContent('tasks.txt', "title\nA\n")])
            ->assertSessionHasNoErrors();

        Queue::assertPushed(ImportTasks::class);
    }

    #[Test]
    public function the_file_is_validated(): void
    {
        $member = $this->memberOf($this->organization);

        $this->actingAs($member)
            ->from("/projects/{$this->project->id}/tasks")
            ->post("/projects/{$this->project->id}/imports", [])
            ->assertRedirect("/projects/{$this->project->id}/tasks")
            ->assertSessionHasErrors('file');

        $this->actingAs($member)
            ->post("/projects/{$this->project->id}/imports", ['file' => UploadedFile::fake()->createWithContent('tasks.xlsx', 'title')])
            ->assertSessionHasErrors('file');

        $this->actingAs($member)
            ->post("/projects/{$this->project->id}/imports", ['file' => UploadedFile::fake()->create('tasks.csv', 2049, 'text/csv')])
            ->assertSessionHasErrors('file');

        $this->actingAs($member)
            ->post("/projects/{$this->project->id}/imports", ['file' => 'title,Fix login'])
            ->assertSessionHasErrors('file');

        Queue::assertNothingPushed();
    }

    #[Test]
    public function importing_needs_write_access(): void
    {
        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->post("/projects/{$this->project->id}/imports", ['file' => $this->csv()])
            ->assertForbidden();

        $this->actingAs(User::factory()->create())
            ->post("/projects/{$this->project->id}/imports", ['file' => $this->csv()])
            ->assertNotFound();

        $this->project->update(['archived_at' => now()]);
        $this->actingAs($this->memberOf($this->organization))
            ->post("/projects/{$this->project->id}/imports", ['file' => $this->csv()])
            ->assertForbidden();

        Queue::assertNothingPushed();
    }

    private function csv(): UploadedFile
    {
        return UploadedFile::fake()->createWithContent('tasks.csv', "title\nFix login\n");
    }
}
