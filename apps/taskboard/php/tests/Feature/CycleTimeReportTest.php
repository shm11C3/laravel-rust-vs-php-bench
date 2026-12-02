<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class CycleTimeReportTest extends TestCase
{
    private Organization $organization;

    private User $admin;

    private Project $project;

    protected function setUp(): void
    {
        parent::setUp();

        $this->travelTo('2026-12-02 12:00:00');
        $this->organization = Organization::factory()->create();
        $this->admin = $this->memberOf($this->organization, Role::Admin);
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB', 'name' => 'Website']);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->get("/organizations/{$this->organization->id}/reports/cycle-time")->assertRedirect('/login');
    }

    #[Test]
    public function only_admins_see_the_report(): void
    {
        $this->actingAs($this->memberOf($this->organization))->get("/organizations/{$this->organization->id}/reports/cycle-time")->assertForbidden();
        $this->actingAs(User::factory()->create())->get("/organizations/{$this->organization->id}/reports/cycle-time")->assertNotFound();
    }

    #[Test]
    public function the_default_period_is_the_last_twelve_weeks(): void
    {
        $this->completedTask($this->project, '2026-12-01 08:00', '2026-12-01 20:00');
        $this->completedTask($this->project, '2026-09-01 08:00', '2026-09-08 07:00');

        $this->actingAs($this->admin)
            ->get("/organizations/{$this->organization->id}/reports/cycle-time")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Reports/CycleTime')
                ->where('from', '2026-09-10')
                ->where('to', '2026-12-02')
                ->where('project_id', null)
                ->has('weeks', 13)
                ->where('weeks.0', ['week_start' => '2026-09-07', 'completed' => 0, 'average_hours' => null, 'median_hours' => null, 'p90_hours' => null])
                ->where('weeks.12', ['week_start' => '2026-11-30', 'completed' => 1, 'average_hours' => 12, 'median_hours' => 12, 'p90_hours' => 12])
                ->where('overall.completed', 1)
                ->where('projects', [['id' => $this->project->id, 'key' => 'WEB', 'name' => 'Website']]));
    }

    #[Test]
    public function tasks_are_summarised_by_completion_week_and_project(): void
    {
        $api = $this->projectIn($this->organization, ['key' => 'API', 'name' => 'API']);
        $this->completedTask($this->project, '2026-11-02 00:00', '2026-11-02 01:30');
        $this->completedTask($this->project, '2026-11-01 00:00', '2026-11-03 00:00');
        $this->completedTask($api, '2026-11-01 00:00', '2026-11-04 00:00');
        $this->completedTask($this->project, '2026-11-01 00:00', '2026-11-15 23:59');
        $this->completedTask($this->project, '2026-11-01 00:00', '2026-11-16 00:00');
        $this->taskIn($this->project);
        $this->completedTask($this->projectIn(Organization::factory()->create()), '2026-11-01 00:00', '2026-11-03 00:00');

        $this->actingAs($this->admin)
            ->get("/organizations/{$this->organization->id}/reports/cycle-time?from=2026-11-02&to=2026-11-15")
            ->assertInertia(fn (Assert $page) => $page
                ->where('from', '2026-11-02')
                ->where('to', '2026-11-15')
                ->has('weeks', 2)
                ->where('weeks.0', ['week_start' => '2026-11-02', 'completed' => 3, 'average_hours' => 40.5, 'median_hours' => 48, 'p90_hours' => 72])
                ->where('weeks.1.completed', 1)
                ->where('weeks.1.average_hours', 360)
                ->where('overall', ['completed' => 4, 'average_hours' => 120.4, 'median_hours' => 48, 'p90_hours' => 360])
                ->where('projects.0.key', 'API'));

        $this->actingAs($this->admin)
            ->get("/organizations/{$this->organization->id}/reports/cycle-time?from=2026-11-02&to=2026-11-15&project_id={$api->id}")
            ->assertInertia(fn (Assert $page) => $page
                ->where('project_id', $api->id)
                ->where('overall', ['completed' => 1, 'average_hours' => 72, 'median_hours' => 72, 'p90_hours' => 72]));
    }

    #[Test]
    public function the_period_and_project_are_validated(): void
    {
        $url = "/organizations/{$this->organization->id}/reports/cycle-time";
        $foreign = $this->projectIn(Organization::factory()->create());

        $this->actingAs($this->admin)->from('/dashboard')->get("{$url}?from=2026-12-02&to=2026-12-01")
            ->assertRedirect('/dashboard')
            ->assertSessionHasErrors('to');
        $this->actingAs($this->admin)->get("{$url}?from=2025-11-30&to=2026-12-01")->assertSessionHasErrors('to');
        $this->actingAs($this->admin)->get("{$url}?from=2025-12-01&to=2026-12-01")->assertOk();
        $this->actingAs($this->admin)->get("{$url}?from=yesterday")->assertSessionHasErrors('from');
        $this->actingAs($this->admin)->get("{$url}?project_id={$foreign->id}")->assertSessionHasErrors('project_id');
    }

    private function completedTask(Project $project, string $createdAt, string $completedAt): void
    {
        $this->taskIn($project, ['created_at' => $createdAt, 'completed_at' => $completedAt]);
    }
}
