<?php

namespace App\Models;

use App\Enums\CustomFieldKind;
use App\Models\Concerns\HasPosition;
use Database\Factories\CustomFieldFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;

#[Fillable(['project_id', 'name', 'kind', 'options', 'required', 'position'])]
class CustomField extends Model
{
    /** @use HasFactory<CustomFieldFactory> */
    use HasFactory, HasPosition;

    /**
     * @return BelongsTo<Project, $this>
     */
    public function project(): BelongsTo
    {
        return $this->belongsTo(Project::class);
    }

    /**
     * @return HasMany<CustomFieldValue, $this>
     */
    public function values(): HasMany
    {
        return $this->hasMany(CustomFieldValue::class);
    }

    /**
     * Why a value can't be set on this field, or null when it can. Null clears the value.
     */
    public function problemWith(mixed $value): ?string
    {
        if ($value === null) {
            return $this->required ? 'This field is required.' : null;
        }

        return $this->kind->problemWith($value, $this->options ?? []);
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'kind' => CustomFieldKind::class,
            'options' => 'array',
            'required' => 'boolean',
            'position' => 'integer',
        ];
    }
}
