<?php

namespace App\Policies;

use App\Models\ApiToken;
use App\Models\User;
use Illuminate\Auth\Access\Response;

class ApiTokenPolicy
{
    public function delete(User $user, ApiToken $apiToken): Response
    {
        return $apiToken->user_id === $user->id ? Response::allow() : Response::denyAsNotFound();
    }
}
