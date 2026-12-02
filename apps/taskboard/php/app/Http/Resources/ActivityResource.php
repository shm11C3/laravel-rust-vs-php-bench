<?php

namespace App\Http\Resources;

use App\Models\Activity;
use Illuminate\Http\Request;
use Illuminate\Http\Resources\Json\JsonResource;

/**
 * Expects the user relation to be loaded; the task is included when task.project is loaded.
 *
 * @mixin Activity
 */
class ActivityResource extends JsonResource
{
    /**
     * @return array<string, mixed>
     */
    public function toArray(Request $request): array
    {
        return [
            'id' => $this->id,
            'kind' => $this->kind,
            'properties' => (object) $this->properties,
            'created_at' => $this->created_at,
            'user' => $this->user?->toRef(),
            'task' => $this->whenLoaded('task', fn () => [
                'id' => $this->task->id,
                'key' => $this->task->key,
                'title' => $this->task->title,
            ]),
        ];
    }
}
