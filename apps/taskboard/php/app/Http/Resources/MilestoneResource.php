<?php

namespace App\Http\Resources;

use App\Models\Milestone;
use App\Support\MilestoneProgress;
use Illuminate\Http\Request;
use Illuminate\Http\Resources\Json\JsonResource;

/**
 * Expects the counts loaded by Milestone::withProgress() or loadProgress().
 *
 * @mixin Milestone
 *
 * @property-read int|null $tasks_count
 * @property-read int|null $done_tasks_count
 */
class MilestoneResource extends JsonResource
{
    /**
     * @return array<string, mixed>
     */
    public function toArray(Request $request): array
    {
        return [
            'id' => $this->id,
            'project_id' => $this->project_id,
            'name' => $this->name,
            'description' => $this->description,
            'starts_on' => $this->starts_on?->toDateString(),
            'due_on' => $this->due_on?->toDateString(),
            'closed_at' => $this->closed_at,
            'created_at' => $this->created_at,
            'updated_at' => $this->updated_at,
            'progress' => MilestoneProgress::of((int) $this->tasks_count, (int) $this->done_tasks_count),
        ];
    }
}
