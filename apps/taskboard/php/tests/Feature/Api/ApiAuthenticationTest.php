<?php

namespace Tests\Feature\Api;

use App\Models\ApiToken;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Illuminate\Support\Carbon;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ApiAuthenticationTest extends TestCase
{
    private User $user;

    private Project $project;

    protected function setUp(): void
    {
        parent::setUp();

        $organization = Organization::factory()->create();
        $this->project = $this->projectIn($organization);
        $this->user = $this->memberOf($organization);
    }

    #[Test]
    public function requests_without_a_valid_token_are_unauthorized(): void
    {
        $this->getJson('/api/v1/projects')->assertUnauthorized()->assertExactJson(['message' => 'Unauthenticated.']);
        $this->get('/api/v1/projects')->assertUnauthorized();
        $this->withBearer('tb_'.str_repeat('x', 40))->getJson('/api/v1/projects')->assertUnauthorized();
        $this->withBearer('')->postJson("/api/v1/projects/{$this->project->id}/tasks", ['title' => 'Nope'])->assertUnauthorized();
    }

    #[Test]
    public function a_session_does_not_authenticate_the_api(): void
    {
        $this->actingAs($this->user)->getJson('/api/v1/projects')->assertUnauthorized();
    }

    #[Test]
    public function expired_tokens_are_unauthorized(): void
    {
        $plainText = ApiToken::generatePlainText();
        ApiToken::factory()->for($this->user)->plainText($plainText)->create(['expires_at' => now()->subMinute()]);

        $this->withBearer($plainText)->getJson('/api/v1/projects')->assertUnauthorized();
    }

    #[Test]
    public function unexpired_tokens_work(): void
    {
        $plainText = ApiToken::generatePlainText();
        ApiToken::factory()->for($this->user)->plainText($plainText)->create(['expires_at' => now()->addDay()]);

        $this->withBearer($plainText)->getJson('/api/v1/projects')->assertOk();
    }

    #[Test]
    public function successful_requests_record_when_the_token_was_used(): void
    {
        Carbon::setTestNow('2026-12-02 10:00:00');
        $plainText = ApiToken::generatePlainText();
        $token = ApiToken::factory()->for($this->user)->plainText($plainText)->create();

        $this->withBearer($plainText)->getJson('/api/v1/projects/999999')->assertNotFound();
        $this->assertNull($token->fresh()->last_used_at);

        $this->getJson("/api/v1/projects/{$this->project->id}")->assertOk();
        $this->assertSame('2026-12-02 10:00:00', $token->fresh()->last_used_at->toDateTimeString());
    }

    #[Test]
    public function abilities_limit_what_a_token_may_do(): void
    {
        $task = $this->taskIn($this->project);

        $this->withApiToken($this->user, ['read']);
        $this->getJson("/api/v1/tasks/{$task->id}")->assertOk();
        $this->patchJson("/api/v1/tasks/{$task->id}", ['title' => 'Renamed'])->assertForbidden()->assertJsonStructure(['message']);
        $this->deleteJson("/api/v1/tasks/{$task->id}")->assertForbidden();
        $this->postJson("/api/v1/tasks/{$task->id}/comments", ['body' => 'Hi'])->assertForbidden();

        $this->withApiToken($this->user, ['write']);
        $this->getJson("/api/v1/tasks/{$task->id}")->assertForbidden();
        $this->patchJson("/api/v1/tasks/{$task->id}", ['title' => 'Renamed'])->assertOk();
    }

    #[Test]
    public function the_ability_check_comes_before_looking_up_the_record(): void
    {
        $this->withApiToken($this->user, ['read'])->deleteJson('/api/v1/tasks/999999')->assertForbidden();
    }

    #[Test]
    public function each_token_may_make_sixty_requests_a_minute(): void
    {
        $first = ApiToken::generatePlainText();
        $second = ApiToken::generatePlainText();
        ApiToken::factory()->for($this->user)->plainText($first)->create();
        ApiToken::factory()->for($this->user)->plainText($second)->create();

        $this->withBearer($first);
        for ($i = 0; $i < 60; $i++) {
            $this->getJson('/api/v1/projects')->assertOk();
        }

        $this->getJson('/api/v1/projects')->assertTooManyRequests()->assertJsonStructure(['message']);
        $this->withBearer($second)->getJson('/api/v1/projects')->assertOk();

        $this->travel(61)->seconds();
        $this->withBearer($first)->getJson('/api/v1/projects')->assertOk();
    }
}
