<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\TimeEntry;
use App\Models\User;
use Illuminate\Support\Carbon;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TimeReportTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    protected function setUp(): void
    {
        parent::setUp();

        Carbon::setTestNow('2026-12-02 10:00:00');
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->member = $this->memberOf($this->organization, attributes: ['name' => 'Mia']);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->get("/projects/{$this->project->id}/time-report")->assertRedirect('/login');
    }

    #[Test]
    public function it_defaults_to_the_28_days_ending_today(): void
    {
        $this->actingAs($this->member)
            ->get("/projects/{$this->project->id}/time-report")
            ->assertInertia(fn (Assert $page) => $page
                ->component('TimeReports/Show')
                ->where('project.id', $this->project->id)
                ->where('from', '2026-11-05')
                ->where('to', '2026-12-02')
                ->where('total', ['minutes' => 0, 'formatted' => '0h 0m'])
                ->where('by_user', [])
                ->where('by_label', [])
                ->has('by_week', 5)
                ->where('by_week.0', ['week_start' => '2026-11-02', 'minutes' => 0, 'formatted' => '0h 0m'])
                ->where('by_week.4.week_start', '2026-11-30'));
    }

    #[Test]
    public function today_follows_the_users_timezone(): void
    {
        $this->member->update(['timezone' => 'Pacific/Auckland']);
        Carbon::setTestNow('2026-12-02 12:00:00');

        $this->actingAs($this->member)
            ->get("/projects/{$this->project->id}/time-report")
            ->assertInertia(fn (Assert $page) => $page->where('from', '2026-11-06')->where('to', '2026-12-03'));
    }

    #[Test]
    public function it_totals_time_by_user_label_and_week(): void
    {
        $bug = Label::factory()->for($this->project)->create(['name' => 'bug', 'color' => '#ff0000']);
        $ui = Label::factory()->for($this->project)->create(['name' => 'ui', 'color' => '#00ff00']);
        $ada = $this->memberOf($this->organization, attributes: ['name' => 'Ada']);
        $labelled = $this->taskIn($this->project);
        $labelled->labels()->attach([$bug->id, $ui->id]);
        $plain = $this->taskIn($this->project);

        TimeEntry::factory()->for($labelled)->for($this->member)->create(['spent_on' => '2026-11-23', 'minutes' => 90]);
        TimeEntry::factory()->for($labelled)->for($ada)->create(['spent_on' => '2026-11-30', 'minutes' => 30]);
        TimeEntry::factory()->for($plain)->for($ada)->create(['spent_on' => '2026-12-01', 'minutes' => 150]);
        TimeEntry::factory()->for($plain)->for($ada)->create(['spent_on' => '2026-11-22', 'minutes' => 600]);
        TimeEntry::factory()->for($this->taskIn($this->projectIn($this->organization)))->for($ada)->create(['spent_on' => '2026-11-30']);

        $this->actingAs($this->member)
            ->get("/projects/{$this->project->id}/time-report?from=2026-11-23&to=2026-12-02")
            ->assertInertia(fn (Assert $page) => $page
                ->where('from', '2026-11-23')
                ->where('to', '2026-12-02')
                ->where('total', ['minutes' => 270, 'formatted' => '4h 30m'])
                ->where('by_user', [
                    ['user' => ['id' => $ada->id, 'name' => 'Ada'], 'minutes' => 180, 'formatted' => '3h 0m'],
                    ['user' => ['id' => $this->member->id, 'name' => 'Mia'], 'minutes' => 90, 'formatted' => '1h 30m'],
                ])
                ->where('by_label', [
                    ['label' => null, 'minutes' => 150, 'formatted' => '2h 30m'],
                    ['label' => ['id' => $bug->id, 'name' => 'bug', 'color' => '#ff0000'], 'minutes' => 120, 'formatted' => '2h 0m'],
                    ['label' => ['id' => $ui->id, 'name' => 'ui', 'color' => '#00ff00'], 'minutes' => 120, 'formatted' => '2h 0m'],
                ])
                ->where('by_week', [
                    ['week_start' => '2026-11-23', 'minutes' => 90, 'formatted' => '1h 30m'],
                    ['week_start' => '2026-11-30', 'minutes' => 180, 'formatted' => '3h 0m'],
                ]));
    }

    #[Test]
    public function it_validates_the_period(): void
    {
        $url = "/projects/{$this->project->id}/time-report";

        $this->actingAs($this->member)
            ->from($url)
            ->get("{$url}?from=2026-12-02&to=2026-12-01")
            ->assertRedirect($url)
            ->assertSessionHasErrors('to');

        $this->actingAs($this->member)->get("{$url}?from=2025-12-01&to=2026-12-02")->assertSessionHasErrors('to');
        $this->actingAs($this->member)->get("{$url}?from=yesterday&to=2026-13-01")->assertSessionHasErrors(['from', 'to']);
        $this->actingAs($this->member)->get("{$url}?from=2025-12-02&to=2026-12-02")->assertOk()->assertSessionHasNoErrors();
    }

    #[Test]
    public function only_members_who_can_see_the_project_get_reports(): void
    {
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);

        $this->actingAs($this->memberOf($this->organization, Role::Guest))->get("/projects/{$this->project->id}/time-report")->assertForbidden();
        $this->actingAs(User::factory()->create())->get("/projects/{$this->project->id}/time-report")->assertNotFound();
        $this->actingAs($this->member)->get("/projects/{$private->id}/time-report")->assertNotFound();
    }
}
