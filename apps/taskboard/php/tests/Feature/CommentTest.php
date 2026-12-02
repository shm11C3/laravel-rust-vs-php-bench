<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Events\CommentEdited;
use App\Events\CommentPosted;
use App\Models\Comment;
use App\Models\Organization;
use App\Models\Task;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class CommentTest extends TestCase
{
    private Organization $organization;

    private Task $task;

    private User $guest;

    protected function setUp(): void
    {
        parent::setUp();

        Event::fake();
        $this->organization = Organization::factory()->create();
        $this->task = $this->taskIn($this->projectIn($this->organization));
        $this->guest = $this->memberOf($this->organization, Role::Guest, ['name' => 'Gus Guest']);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $comment = Comment::factory()->for($this->task)->create();

        $this->post("/tasks/{$this->task->id}/comments", ['body' => 'Hi'])->assertRedirect('/login');
        $this->put("/comments/{$comment->id}", ['body' => 'Hi'])->assertRedirect('/login');
        $this->delete("/comments/{$comment->id}")->assertRedirect('/login');
    }

    #[Test]
    public function anyone_who_can_see_the_project_can_comment_and_mention_members(): void
    {
        $ada = $this->memberOf($this->organization, attributes: ['name' => 'Ada Lovelace']);
        $grace = $this->memberOf($this->organization, attributes: ['name' => 'Grace Hopper']);
        User::factory()->create(['name' => 'Linus']);

        $this->actingAs($this->guest)
            ->post("/tasks/{$this->task->id}/comments", ['body' => '@AdaLovelace @gracehopper @linus @GusGuest have a look'])
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');

        $comment = Comment::sole();
        $this->assertSame($this->guest->id, $comment->user_id);
        $this->assertNull($comment->edited_at);
        $this->assertEqualsCanonicalizing([$ada->id, $grace->id], $comment->mentions()->pluck('user_id')->all());
        $this->assertTrue($this->task->watchers()->whereKey($this->guest->id)->exists());
        Event::assertDispatched(CommentPosted::class, fn (CommentPosted $event) => $event->comment->is($comment)
            && $event->mentionedUserIds === [$ada->id, $grace->id]);
    }

    #[Test]
    public function commenting_twice_keeps_one_watcher_row(): void
    {
        $this->actingAs($this->guest)->post("/tasks/{$this->task->id}/comments", ['body' => 'One']);
        $this->actingAs($this->guest)->post("/tasks/{$this->task->id}/comments", ['body' => 'Two']);

        $this->assertSame(1, $this->task->watchers()->count());
    }

    #[Test]
    public function store_validates_the_body(): void
    {
        $this->actingAs($this->guest)
            ->from("/tasks/{$this->task->id}")
            ->post("/tasks/{$this->task->id}/comments", ['body' => str_repeat('a', 10001)])
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHasErrors('body');

        $this->actingAs($this->guest)->post("/tasks/{$this->task->id}/comments", ['body' => ''])->assertSessionHasErrors('body');

        $this->assertDatabaseCount('comments', 0);
    }

    #[Test]
    public function outsiders_and_archived_projects_reject_comments(): void
    {
        $this->actingAs(User::factory()->create())
            ->post("/tasks/{$this->task->id}/comments", ['body' => 'Hi'])
            ->assertNotFound();

        $archivedTask = $this->taskIn($this->projectIn($this->organization, ['archived_at' => now()]));
        $this->actingAs($this->guest)
            ->post("/tasks/{$archivedTask->id}/comments", ['body' => 'Hi'])
            ->assertForbidden();
    }

    #[Test]
    public function authors_can_edit_and_new_mentions_are_reported(): void
    {
        $ada = $this->memberOf($this->organization, attributes: ['name' => 'Ada']);
        $bob = $this->memberOf($this->organization, attributes: ['name' => 'Bob']);
        $carol = $this->memberOf($this->organization, attributes: ['name' => 'Carol']);
        $comment = Comment::factory()->for($this->task)->for($this->guest, 'author')->create(['body' => '@ada @bob']);
        $comment->syncMentions();

        $this->actingAs($this->guest)
            ->put("/comments/{$comment->id}", ['body' => '@bob @carol'])
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');

        $comment->refresh();
        $this->assertSame('@bob @carol', $comment->body);
        $this->assertNotNull($comment->edited_at);
        $this->assertEqualsCanonicalizing([$bob->id, $carol->id], $comment->mentions()->pluck('user_id')->all());
        $this->assertNotContains($ada->id, $comment->mentions()->pluck('user_id')->all());
        Event::assertDispatched(CommentEdited::class, fn (CommentEdited $event) => $event->newlyMentionedUserIds === [$carol->id]);
    }

    #[Test]
    public function admins_can_edit_and_delete_any_comment_but_members_cannot(): void
    {
        $comment = Comment::factory()->for($this->task)->for($this->guest, 'author')->create();
        $member = $this->memberOf($this->organization);
        $admin = $this->memberOf($this->organization, Role::Admin);

        $this->actingAs($member)->put("/comments/{$comment->id}", ['body' => 'Hijack'])->assertForbidden();
        $this->actingAs($member)->delete("/comments/{$comment->id}")->assertForbidden();
        $this->actingAs(User::factory()->create())->put("/comments/{$comment->id}", ['body' => 'Hijack'])->assertNotFound();
        $this->actingAs(User::factory()->create())->delete("/comments/{$comment->id}")->assertNotFound();

        $this->actingAs($admin)->put("/comments/{$comment->id}", ['body' => 'Moderated'])->assertRedirect("/tasks/{$this->task->id}");
        $this->assertSame('Moderated', $comment->fresh()->body);

        $this->actingAs($admin)
            ->delete("/comments/{$comment->id}")
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');
        $this->assertModelMissing($comment);
    }

    #[Test]
    public function authors_can_delete_their_comments(): void
    {
        $comment = Comment::factory()->for($this->task)->for($this->guest, 'author')->create();
        $comment->mentions()->create(['user_id' => $this->memberOf($this->organization)->id]);

        $this->actingAs($this->guest)->delete("/comments/{$comment->id}")->assertRedirect("/tasks/{$this->task->id}");

        $this->assertModelMissing($comment);
        $this->assertDatabaseCount('mentions', 0);
    }

    #[Test]
    public function update_validates_the_body(): void
    {
        $comment = Comment::factory()->for($this->task)->for($this->guest, 'author')->create();

        $this->actingAs($this->guest)
            ->from("/tasks/{$this->task->id}")
            ->put("/comments/{$comment->id}", ['body' => ''])
            ->assertSessionHasErrors('body');
    }
}
