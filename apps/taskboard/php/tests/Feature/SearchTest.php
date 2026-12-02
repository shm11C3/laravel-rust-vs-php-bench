<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Comment;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class SearchTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB', 'name' => 'Website']);
        $this->member = $this->memberOf($this->organization, Role::Guest);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->get("/organizations/{$this->organization->id}/search?q=login")->assertRedirect('/login');
    }

    #[Test]
    public function outsiders_get_a_404(): void
    {
        $this->actingAs(User::factory()->create())
            ->get("/organizations/{$this->organization->id}/search?q=login")
            ->assertNotFound();
    }

    #[Test]
    public function it_finds_tasks_by_title_description_or_key(): void
    {
        $byTitle = $this->taskIn($this->project, ['title' => 'Fix LOGIN redirect', 'created_at' => now()->subDay()]);
        $byDescription = $this->taskIn($this->project, ['title' => 'Auth', 'description' => 'The login page breaks']);
        $this->taskIn($this->project, ['title' => 'Unrelated', 'description' => null]);

        $this->actingAs($this->member)
            ->get("/organizations/{$this->organization->id}/search?q=Login")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Search/Index')
                ->where('organization.id', $this->organization->id)
                ->where('q', 'Login')
                ->where('tasks', fn ($tasks) => collect($tasks)->pluck('id')->all() === [$byDescription->id, $byTitle->id])
                ->where('tasks.0.project', ['id' => $this->project->id, 'key' => 'WEB', 'name' => 'Website'])
                ->where('tasks.0.key', "WEB-{$byDescription->number}")
                ->has('tasks.0.labels'));

        $this->actingAs($this->member)
            ->get("/organizations/{$this->organization->id}/search?q=web-{$byTitle->number}")
            ->assertInertia(fn (Assert $page) => $page
                ->where('tasks', fn ($tasks) => collect($tasks)->pluck('id')->all() === [$byTitle->id])
                ->where('projects', []));
    }

    #[Test]
    public function it_finds_projects_by_name_or_key(): void
    {
        $api = $this->projectIn($this->organization, ['key' => 'API', 'name' => 'Backend']);
        $archived = $this->projectIn($this->organization, ['key' => 'OLD', 'name' => 'Legacy api', 'archived_at' => now()]);
        $this->projectIn(Organization::factory()->create(), ['key' => 'API', 'name' => 'Theirs']);

        $this->actingAs($this->member)
            ->get("/organizations/{$this->organization->id}/search?q=api")
            ->assertInertia(fn (Assert $page) => $page->where('projects', [
                ['id' => $archived->id, 'key' => 'OLD', 'name' => 'Legacy api'],
                ['id' => $api->id, 'key' => 'API', 'name' => 'Backend'],
            ]));
    }

    #[Test]
    public function it_finds_comments_with_an_excerpt(): void
    {
        $task = $this->taskIn($this->project, ['title' => 'Release']);
        $author = $this->memberOf($this->organization, attributes: ['name' => 'Ada']);
        $comment = Comment::factory()->for($task)->for($author, 'author')->create([
            'body' => str_repeat('a', 50).'Deploy window'.str_repeat('b', 50),
        ]);
        Comment::factory()->for($task)->create(['body' => 'Nothing to see']);

        $this->actingAs($this->member)
            ->get("/organizations/{$this->organization->id}/search?q=deploy")
            ->assertInertia(fn (Assert $page) => $page
                ->has('comments', 1)
                ->where('comments.0.id', $comment->id)
                ->where('comments.0.excerpt', str_repeat('a', 40).'Deploy window'.str_repeat('b', 33))
                ->where('comments.0.task', ['id' => $task->id, 'key' => "WEB-{$task->number}", 'title' => 'Release'])
                ->where('comments.0.user', ['id' => $author->id, 'name' => 'Ada'])
                ->has('comments.0.created_at'));
    }

    #[Test]
    public function only_projects_the_user_can_see_are_searched(): void
    {
        $private = $this->projectIn($this->organization, ['key' => 'SEC', 'name' => 'Secret login', 'visibility' => Visibility::Private]);
        $hidden = $this->taskIn($private, ['title' => 'Secret login task']);
        Comment::factory()->for($hidden)->create(['body' => 'login secrets']);
        $archived = $this->projectIn($this->organization, ['archived_at' => now()]);
        $old = $this->taskIn($archived, ['title' => 'Old login bug']);
        $this->taskIn($this->projectIn(Organization::factory()->create()), ['title' => 'Foreign login']);

        $this->actingAs($this->member)
            ->get("/organizations/{$this->organization->id}/search?q=login")
            ->assertInertia(fn (Assert $page) => $page
                ->where('tasks', fn ($tasks) => collect($tasks)->pluck('id')->all() === [$old->id])
                ->where('projects', [])
                ->where('comments', []));

        $admin = $this->memberOf($this->organization, Role::Admin);
        $this->actingAs($admin)
            ->get("/organizations/{$this->organization->id}/search?q=login")
            ->assertInertia(fn (Assert $page) => $page->has('tasks', 2)->has('projects', 1)->has('comments', 1));
    }

    #[Test]
    public function results_are_limited_to_twenty_of_each_kind(): void
    {
        foreach (range(1, 21) as $i) {
            $this->taskIn($this->project, ['title' => "Bug {$i}"]);
        }

        $this->actingAs($this->member)
            ->get("/organizations/{$this->organization->id}/search?q=bug")
            ->assertInertia(fn (Assert $page) => $page->has('tasks', 20)->where('tasks.0.title', 'Bug 21'));
    }

    #[Test]
    public function queries_outside_two_to_a_hundred_characters_find_nothing(): void
    {
        $this->taskIn($this->project, ['title' => 'a']);

        foreach (['a', ' a ', str_repeat('a', 101)] as $q) {
            $this->actingAs($this->member)
                ->get("/organizations/{$this->organization->id}/search?q=".urlencode($q))
                ->assertInertia(fn (Assert $page) => $page->where('tasks', [])->where('projects', [])->where('comments', []));
        }

        $this->actingAs($this->member)
            ->get("/organizations/{$this->organization->id}/search")
            ->assertInertia(fn (Assert $page) => $page->where('q', null)->where('tasks', []));
    }

    #[Test]
    public function like_wildcards_are_matched_literally(): void
    {
        $this->taskIn($this->project, ['title' => 'Plain title']);
        $percent = $this->taskIn($this->project, ['title' => 'Coverage at 100%']);

        $this->actingAs($this->member)
            ->get("/organizations/{$this->organization->id}/search?q=".urlencode('0%'))
            ->assertInertia(fn (Assert $page) => $page->where('tasks', fn ($tasks) => collect($tasks)->pluck('id')->all() === [$percent->id]));
    }
}
