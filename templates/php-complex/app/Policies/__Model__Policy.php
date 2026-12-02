<?php

namespace App\Policies;

use App\Models\__Model__;
use App\Models\User;

class __Model__Policy
{
    public function update(User $user, __Model__ $__model__): bool
    {
        return $user->id === $__model__->user_id;
    }

    public function delete(User $user, __Model__ $__model__): bool
    {
        return $user->id === $__model__->user_id;
    }
}
