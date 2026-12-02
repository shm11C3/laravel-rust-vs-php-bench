<?php

namespace App\Policies;

use App\Models\Column;
use App\Models\Project;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class ColumnPolicy
{
    use ChecksMembership;

    public function create(User $user, Project $project): Response
    {
        return $this->requireProjectManager($user, $project);
    }

    public function update(User $user, Column $column): Response
    {
        return $this->requireProjectManager($user, $column->project);
    }

    public function delete(User $user, Column $column): Response
    {
        return $this->requireProjectManager($user, $column->project);
    }
}
