<?php

namespace Tests\Feature;

use App\Enums\NotificationKind;
use App\Models\Organization;
use App\Models\User;
use App\Models\UserNotification;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class NotificationTest extends TestCase
{
    private User $user;

    protected function setUp(): void
    {
        parent::setUp();

        $this->user = User::factory()->create();
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $notification = UserNotification::factory()->create();

        $this->get('/notifications')->assertRedirect('/login');
        $this->post('/notification-reads', ['notification_id' => $notification->id])->assertRedirect('/login');
        $this->delete("/notification-reads/{$notification->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_unread_first_then_newest(): void
    {
        $task = $this->taskIn($this->projectIn(Organization::factory()->create(), ['key' => 'WEB']), ['title' => 'Fix login']);
        $oldUnread = UserNotification::factory()->for($this->user)->create(['created_at' => now()->subDays(3)]);
        $newRead = UserNotification::factory()->for($this->user)->read()->create(['created_at' => now()->subDay()]);
        $newUnread = UserNotification::factory()->for($this->user)->create([
            'kind' => NotificationKind::Mentioned,
            'task_id' => $task->id,
            'data' => ['task_key' => "WEB-{$task->number}", 'task_title' => 'Fix login', 'actor_name' => 'Ada', 'excerpt' => 'Look'],
            'created_at' => now()->subHours(2),
        ]);
        UserNotification::factory()->create();

        $this->actingAs($this->user)
            ->get('/notifications')
            ->assertInertia(fn (Assert $page) => $page
                ->component('Notifications/Index')
                ->where('unread_notifications', 2)
                ->has('notifications.data', 3)
                ->where('notifications.per_page', 30)
                ->where('notifications.data.0.id', $newUnread->id)
                ->where('notifications.data.0.kind', 'mentioned')
                ->where('notifications.data.0.data.excerpt', 'Look')
                ->where('notifications.data.0.read_at', null)
                ->where('notifications.data.0.task', ['id' => $task->id, 'key' => "WEB-{$task->number}", 'title' => 'Fix login'])
                ->where('notifications.data.1.id', $oldUnread->id)
                ->where('notifications.data.1.task', null)
                ->where('notifications.data.2.id', $newRead->id));
    }

    #[Test]
    public function index_paginates_by_thirty(): void
    {
        UserNotification::factory()->for($this->user)->count(31)->create();

        $this->actingAs($this->user)
            ->get('/notifications?page=2')
            ->assertInertia(fn (Assert $page) => $page
                ->has('notifications.data', 1)
                ->where('notifications.total', 31)
                ->where('notifications.current_page', 2));
    }

    #[Test]
    public function one_notification_can_be_marked_as_read(): void
    {
        $notification = UserNotification::factory()->for($this->user)->create();
        $other = UserNotification::factory()->for($this->user)->create();

        $this->actingAs($this->user)
            ->post('/notification-reads', ['notification_id' => $notification->id])
            ->assertRedirect('/notifications')
            ->assertSessionHas('success');

        $this->assertNotNull($notification->fresh()->read_at);
        $this->assertNull($other->fresh()->read_at);
    }

    #[Test]
    public function marking_a_read_notification_keeps_its_read_time(): void
    {
        $notification = UserNotification::factory()->for($this->user)->create(['read_at' => '2026-11-01 10:00:00']);

        $this->actingAs($this->user)->post('/notification-reads', ['notification_id' => $notification->id]);

        $this->assertSame('2026-11-01 10:00:00', $notification->fresh()->read_at->toDateTimeString());
    }

    #[Test]
    public function all_unread_notifications_can_be_marked_as_read(): void
    {
        UserNotification::factory()->for($this->user)->count(2)->create();
        $someoneElses = UserNotification::factory()->create();

        $this->actingAs($this->user)
            ->post('/notification-reads', ['notification_id' => null])
            ->assertRedirect('/notifications')
            ->assertSessionHas('success');

        $this->assertSame(0, $this->user->notifications()->unread()->count());
        $this->assertNull($someoneElses->fresh()->read_at);
    }

    #[Test]
    public function other_peoples_notifications_are_not_found(): void
    {
        $notification = UserNotification::factory()->read()->create();

        $this->actingAs($this->user)->post('/notification-reads', ['notification_id' => $notification->id])->assertNotFound();
        $this->actingAs($this->user)->post('/notification-reads', ['notification_id' => 999999])->assertNotFound();
        $this->actingAs($this->user)->delete("/notification-reads/{$notification->id}")->assertNotFound();

        $this->assertNotNull($notification->fresh()->read_at);
    }

    #[Test]
    public function store_validates_the_notification_id(): void
    {
        $this->actingAs($this->user)
            ->from('/notifications')
            ->post('/notification-reads', ['notification_id' => 'abc'])
            ->assertRedirect('/notifications')
            ->assertSessionHasErrors('notification_id');
    }

    #[Test]
    public function a_notification_can_be_marked_as_unread(): void
    {
        $notification = UserNotification::factory()->for($this->user)->read()->create();

        $this->actingAs($this->user)
            ->delete("/notification-reads/{$notification->id}")
            ->assertRedirect('/notifications')
            ->assertSessionHas('success');

        $this->assertNull($notification->fresh()->read_at);
    }
}
