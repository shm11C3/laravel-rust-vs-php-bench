<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Membership;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use App\Models\UserNotification;
use Illuminate\Support\Carbon;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class DashboardTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $user;

    protected function setUp(): void
    {
        parent::setUp();

        Carbon::setTestNow('2026-12-02 10:00:00'); // a Wednesday
        $this->organization = Organization::factory()->create(['name' => 'Zeta Corp']);
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB', 'name' => 'Website']);
        $this->user = $this->memberOf($this->organization, attributes: ['name' => 'Mia']);
    }

    #[Test]
    public function it_requires_authentication(): void
    {
        $this->get('/dashboard')->assertRedirect('/login');
    }

    #[Test]
    public function a_new_user_sees_an_empty_dashboard(): void
    {
        $this->actingAs(User::factory()->create())
            ->get('/dashboard')
            ->assertInertia(fn (Assert $page) => $page
                ->component('Dashboard')
                ->where('assigned', [])
                ->where('overdue', [])
                ->where('due_this_week', [])
                ->where('notifications', [])
                ->where('organizations', []));
    }

    #[Test]
    public function it_groups_my_open_tasks_by_due_date(): void
    {
        $overdue = $this->mine(['due_on' => '2026-12-01', 'title' => 'Late']);
        $today = $this->mine(['due_on' => '2026-12-02']);
        $sunday = $this->mine(['due_on' => '2026-12-06']);
        $nextWeek = $this->mine(['due_on' => '2026-12-07']);
        $undated = $this->mine(['due_on' => null]);
        $this->mine(['due_on' => '2026-12-01', 'completed_at' => now()]);
        $this->taskIn($this->project, ['due_on' => '2026-12-01', 'assignee_id' => $this->memberOf($this->organization)->id]);

        $this->actingAs($this->user)
            ->get('/dashboard')
            ->assertInertia(fn (Assert $page) => $page
                ->where('assigned', fn ($tasks) => collect($tasks)->pluck('id')->all() === [
                    $overdue->id, $today->id, $sunday->id, $nextWeek->id, $undated->id,
                ])
                ->where('overdue.0.id', $overdue->id)
                ->has('overdue', 1)
                ->where('overdue.0.key', "WEB-{$overdue->number}")
                ->where('overdue.0.title', 'Late')
                ->where('overdue.0.assignee', ['id' => $this->user->id, 'name' => 'Mia'])
                ->where('overdue.0.project', ['id' => $this->project->id, 'key' => 'WEB', 'name' => 'Website'])
                ->has('overdue.0.labels')
                ->has('overdue.0.subtasks_count')
                ->where('due_this_week', fn ($tasks) => collect($tasks)->pluck('id')->all() === [$today->id, $sunday->id]));
    }

    #[Test]
    public function assigned_tasks_are_capped_at_twenty(): void
    {
        foreach (range(1, 21) as $day) {
            $this->mine(['due_on' => now()->addDays($day)->toDateString()]);
        }

        $this->actingAs($this->user)
            ->get('/dashboard')
            ->assertInertia(fn (Assert $page) => $page->has('assigned', 20));
    }

    #[Test]
    public function due_dates_follow_the_users_timezone(): void
    {
        $this->user->update(['timezone' => 'Pacific/Auckland']); // already Thursday there
        $wednesday = $this->mine(['due_on' => '2026-12-02']);
        $thursday = $this->mine(['due_on' => '2026-12-03']);
        Carbon::setTestNow('2026-12-02 12:00:00');

        $this->actingAs($this->user)
            ->get('/dashboard')
            ->assertInertia(fn (Assert $page) => $page
                ->where('overdue.0.id', $wednesday->id)
                ->has('overdue', 1)
                ->where('due_this_week.0.id', $thursday->id)
                ->has('due_this_week', 1));
    }

    #[Test]
    public function tasks_in_projects_i_can_no_longer_see_are_left_out(): void
    {
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $this->taskIn($private, ['assignee_id' => $this->user->id]);
        $this->taskIn($this->projectIn(Organization::factory()->create()), ['assignee_id' => $this->user->id]);

        $this->actingAs($this->user)
            ->get('/dashboard')
            ->assertInertia(fn (Assert $page) => $page->where('assigned', []));
    }

    #[Test]
    public function it_shows_my_five_latest_notifications_and_my_organizations(): void
    {
        $task = $this->taskIn($this->project, ['title' => 'Fix login']);
        $latest = UserNotification::factory()->for($this->user)->read()->create(['task_id' => $task->id, 'created_at' => now()]);
        UserNotification::factory()->for($this->user)->count(5)->create(['created_at' => now()->subDay()]);
        UserNotification::factory()->create();
        $acme = Organization::factory()->create(['name' => 'Acme']);
        Membership::factory()->for($acme)->for($this->user)->role(Role::Owner)->create();

        $this->actingAs($this->user)
            ->get('/dashboard')
            ->assertInertia(fn (Assert $page) => $page
                ->has('notifications', 5)
                ->where('notifications.0.id', $latest->id)
                ->where('notifications.0.task', ['id' => $task->id, 'key' => "WEB-{$task->number}", 'title' => 'Fix login'])
                ->whereNot('notifications.0.read_at', null)
                ->where('organizations', [
                    ['id' => $acme->id, 'name' => 'Acme', 'role' => 'owner'],
                    ['id' => $this->organization->id, 'name' => 'Zeta Corp', 'role' => 'member'],
                ]));
    }

    /**
     * @param  array<string, mixed>  $attributes
     */
    private function mine(array $attributes): Task
    {
        return $this->taskIn($this->project, ['assignee_id' => $this->user->id, ...$attributes]);
    }
}
