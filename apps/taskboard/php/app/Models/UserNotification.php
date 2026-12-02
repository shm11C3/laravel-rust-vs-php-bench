<?php

namespace App\Models;

use App\Enums\NotificationKind;
use Database\Factories\UserNotificationFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Attributes\Scope;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

#[Fillable(['user_id', 'kind', 'task_id', 'data', 'read_at'])]
class UserNotification extends Model
{
    /** @use HasFactory<UserNotificationFactory> */
    use HasFactory;

    /**
     * @return BelongsTo<User, $this>
     */
    public function user(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }

    /**
     * @return BelongsTo<Task, $this>
     */
    public function task(): BelongsTo
    {
        return $this->belongsTo(Task::class);
    }

    /**
     * Notifies the user about a task; comment notifications carry an excerpt of the comment.
     */
    public static function send(int $userId, NotificationKind $kind, Task $task, ?User $actor, ?string $excerpt = null): self
    {
        return static::create([
            'user_id' => $userId,
            'kind' => $kind,
            'task_id' => $task->id,
            'data' => [
                'task_key' => $task->key,
                'task_title' => $task->title,
                'actor_name' => $actor?->name,
                ...($excerpt === null ? [] : ['excerpt' => $excerpt]),
            ],
        ]);
    }

    public function markRead(): void
    {
        if ($this->read_at === null) {
            $this->update(['read_at' => now()]);
        }
    }

    /**
     * @param  Builder<self>  $query
     */
    #[Scope]
    protected function unread(Builder $query): void
    {
        $query->whereNull('read_at');
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'kind' => NotificationKind::class,
            'data' => 'array',
            'read_at' => 'datetime',
        ];
    }
}
