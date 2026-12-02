<?php

namespace App\Events;

use Illuminate\Foundation\Events\Dispatchable;

class __Model__Created
{
    use Dispatchable;

    public function __construct(
        public int $__model__Id,
        public string $email,
    ) {}
}
