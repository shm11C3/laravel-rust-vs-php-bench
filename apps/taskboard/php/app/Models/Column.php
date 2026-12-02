<?php

namespace App\Models;

use App\Models\Concerns\HasPosition;
use App\Support\WipLimit;
use Database\Factories\ColumnFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;

#[Fillable(['project_id', 'name', 'position', 'wip_limit', 'is_done'])]
class Column extends Model
{
    /** @use HasFactory<ColumnFactory> */
    use HasFactory, HasPosition;

    /**
     * @return BelongsTo<Project, $this>
     */
    public function project(): BelongsTo
    {
        return $this->belongsTo(Project::class);
    }

    /**
     * @return HasMany<Task, $this>
     */
    public function tasks(): HasMany
    {
        return $this->hasMany(Task::class)->orderBy('position')->orderBy('id');
    }

    public function wipLimitReached(): bool
    {
        return WipLimit::reached($this->wip_limit, $this->tasks()->open()->count());
    }

    public function nextTaskPosition(): int
    {
        $last = $this->tasks()->max('position');

        return $last === null ? 0 : $last + 1;
    }

    /**
     * @return list<int>
     */
    public function orderedTaskIds(): array
    {
        return $this->tasks()->pluck('id')->all();
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'position' => 'integer',
            'wip_limit' => 'integer',
            'is_done' => 'boolean',
        ];
    }
}
