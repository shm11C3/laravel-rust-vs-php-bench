<?php

namespace App\Models;

use App\Support\Mentions;
use Database\Factories\CommentFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;

#[Fillable(['task_id', 'user_id', 'body', 'edited_at'])]
class Comment extends Model
{
    /** @use HasFactory<CommentFactory> */
    use HasFactory;

    /**
     * @return BelongsTo<Task, $this>
     */
    public function task(): BelongsTo
    {
        return $this->belongsTo(Task::class);
    }

    /**
     * @return BelongsTo<User, $this>
     */
    public function author(): BelongsTo
    {
        return $this->belongsTo(User::class, 'user_id');
    }

    /**
     * @return HasMany<Mention, $this>
     */
    public function mentions(): HasMany
    {
        return $this->hasMany(Mention::class);
    }

    /**
     * @return BelongsToMany<User, $this>
     */
    public function mentionedUsers(): BelongsToMany
    {
        return $this->belongsToMany(User::class, 'mentions')->withTimestamps();
    }

    /**
     * Matches @handles against the organization's members and stores the mentions.
     *
     * @return list<int> ids of users who were not mentioned before
     */
    public function syncMentions(): array
    {
        $members = User::query()
            ->whereIn('id', Membership::query()->select('user_id')->where('organization_id', $this->task->project->organization_id))
            ->pluck('name', 'id');

        $mentioned = Mentions::resolve($this->body, $members, $this->user_id);
        $before = $this->mentions()->pluck('user_id')->all();

        $this->mentions()->whereNotIn('user_id', $mentioned)->delete();
        $added = array_values(array_diff($mentioned, $before));
        $this->mentions()->createMany(array_map(fn (int $id) => ['user_id' => $id], $added));

        return $added;
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'edited_at' => 'datetime',
        ];
    }
}
