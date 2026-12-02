<?php

namespace App\Models\Concerns;

use App\Models\AuditLog;
use Illuminate\Support\Str;

/**
 * Lets the controllers that carry out an organization's administrative actions record
 * them, with the signed-in user and the request's IP address.
 */
trait Auditable
{
    /**
     * Records "{subject type}.{event}", e.g. project.archived.
     *
     * @param  array<string, mixed>  $changes
     */
    public function audit(string $event, array $changes): AuditLog
    {
        $subjectType = Str::snake(class_basename($this));

        return AuditLog::create([
            'organization_id' => $this->auditedOrganizationId(),
            'user_id' => request()->user()?->getKey(),
            'action' => "{$subjectType}.{$event}",
            'subject_type' => $subjectType,
            'subject_id' => $this->getKey(),
            'changes' => $changes,
            'ip_address' => request()->ip(),
        ]);
    }

    /**
     * The unsaved changes as field => [before, after], leaving out timestamps and hidden fields.
     *
     * @return array<string, array{mixed, mixed}>
     */
    public function pendingChanges(): array
    {
        $ignored = [...$this->getHidden(), $this->getCreatedAtColumn(), $this->getUpdatedAtColumn()];
        $changes = [];

        foreach (array_keys($this->getDirty()) as $field) {
            if (! in_array($field, $ignored, true)) {
                $changes[$field] = [$this->getOriginal($field), $this->getAttribute($field)];
            }
        }

        return $changes;
    }

    protected function auditedOrganizationId(): int
    {
        return $this->organization_id;
    }
}
