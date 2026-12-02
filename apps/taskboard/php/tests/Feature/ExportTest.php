<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Jobs\ExportTasks;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Illuminate\Support\Facades\Queue;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ExportTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    protected function setUp(): void
    {
        parent::setUp();

        Queue::fake();
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->post("/projects/{$this->project->id}/exports")->assertRedirect('/login');

        Queue::assertNothingPushed();
    }

    #[Test]
    public function members_can_request_an_export(): void
    {
        $member = $this->memberOf($this->organization);

        $this->actingAs($member)
            ->post("/projects/{$this->project->id}/exports", ['status' => 'open'])
            ->assertRedirect("/projects/{$this->project->id}/tasks")
            ->assertSessionHas('success');

        Queue::assertPushed(ExportTasks::class, fn (ExportTasks $job) => $job->project->is($this->project)
            && $job->requester->is($member)
            && $job->status === 'open');
    }

    #[Test]
    public function the_status_defaults_to_all(): void
    {
        $this->actingAs($this->memberOf($this->organization))->post("/projects/{$this->project->id}/exports", ['status' => null]);

        Queue::assertPushed(ExportTasks::class, fn (ExportTasks $job) => $job->status === 'all');
    }

    #[Test]
    public function the_status_is_validated(): void
    {
        $this->actingAs($this->memberOf($this->organization))
            ->from("/projects/{$this->project->id}/tasks")
            ->post("/projects/{$this->project->id}/exports", ['status' => 'archived'])
            ->assertRedirect("/projects/{$this->project->id}/tasks")
            ->assertSessionHasErrors('status');

        Queue::assertNothingPushed();
    }

    #[Test]
    public function guests_outsiders_and_archived_projects_cannot_export(): void
    {
        $archived = $this->projectIn($this->organization, ['archived_at' => now()]);

        $this->actingAs($this->memberOf($this->organization, Role::Guest))->post("/projects/{$this->project->id}/exports")->assertForbidden();
        $this->actingAs(User::factory()->create())->post("/projects/{$this->project->id}/exports")->assertNotFound();
        $this->actingAs($this->memberOf($this->organization))->post("/projects/{$archived->id}/exports")->assertForbidden();

        Queue::assertNothingPushed();
    }
}
