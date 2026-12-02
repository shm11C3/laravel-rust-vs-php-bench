<?php

namespace App\Policies;

use App\Models\SavedFilter;
use App\Models\User;
use Illuminate\Auth\Access\Response;

class SavedFilterPolicy
{
    public function delete(User $user, SavedFilter $savedFilter): Response
    {
        return $savedFilter->user_id === $user->id ? Response::allow() : Response::denyAsNotFound();
    }
}
