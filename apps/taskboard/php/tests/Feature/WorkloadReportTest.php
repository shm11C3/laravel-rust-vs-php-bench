<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class WorkloadReportTest extends TestCase
{
    private Organization $organization;

    private User $admin;

    private Project $project;

    protected function setUp(): void
    {
        parent::setUp();

        $this->travelTo('2026-12-02 12:00:00');
        $this->organization = Organization::factory()->create();
        $this->admin = $this->memberOf($this->organization, Role::Admin, ['name' => 'Zed']);
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB', 'name' => 'Website']);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->get("/organizations/{$this->organization->id}/reports/workload")->assertRedirect('/login');
    }

    #[Test]
    public function only_admins_see_the_report(): void
    {
        $this->actingAs($this->memberOf($this->organization))->get("/organizations/{$this->organization->id}/reports/workload")->assertForbidden();
        $this->actingAs(User::factory()->create())->get("/organizations/{$this->organization->id}/reports/workload")->assertNotFound();
    }

    #[Test]
    public function rows_show_each_members_open_work(): void
    {
        $ada = $this->memberOf($this->organization, Role::Member, ['name' => 'Ada', 'timezone' => 'Pacific/Kiritimati']);
        $this->memberOf($this->organization, Role::Guest);
        $api = $this->projectIn($this->organization, ['key' => 'API', 'name' => 'API']);
        $archived = $this->projectIn($this->organization, ['archived_at' => now()]);
        $done = $api->columns()->where('is_done', true)->first();

        $this->taskIn($this->project, ['assignee_id' => $ada->id, 'due_on' => '2026-12-02', 'estimate_minutes' => 90]);
        $this->taskIn($api, ['assignee_id' => $ada->id, 'estimate_minutes' => 45]);
        $this->taskIn($api, ['assignee_id' => $ada->id, 'completed_at' => now()], $done);
        $this->taskIn($archived, ['assignee_id' => $ada->id]);
        $this->taskIn($this->project, ['assignee_id' => $this->admin->id, 'due_on' => '2026-12-01']);
        $this->taskIn($this->project, ['due_on' => '2026-12-01']);
        $this->taskIn($this->project);
        $this->taskIn($this->projectIn(Organization::factory()->create()), ['assignee_id' => $ada->id]);

        $this->actingAs($this->admin)
            ->get("/organizations/{$this->organization->id}/reports/workload")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Reports/Workload')
                ->where('organization.id', $this->organization->id)
                ->has('rows', 2)
                ->where('rows.0', [
                    'user' => ['id' => $ada->id, 'name' => 'Ada'],
                    'open_tasks' => 2,
                    'overdue_tasks' => 1,
                    'estimate_minutes' => 135,
                    'estimate_formatted' => '2h 15m',
                    'projects' => [
                        ['id' => $api->id, 'key' => 'API', 'name' => 'API', 'open_tasks' => 1],
                        ['id' => $this->project->id, 'key' => 'WEB', 'name' => 'Website', 'open_tasks' => 1],
                    ],
                ])
                ->where('rows.1.user.id', $this->admin->id)
                ->where('rows.1.open_tasks', 1)
                ->where('rows.1.overdue_tasks', 1)
                ->where('rows.1.estimate_formatted', '0h 0m')
                ->where('unassigned', ['open_tasks' => 2, 'overdue_tasks' => 1]));
    }
}
