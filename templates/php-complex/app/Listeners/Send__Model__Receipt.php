<?php

namespace App\Listeners;

use App\Events\__Model__Created;
use App\Mail\__Model__Receipt;
use Illuminate\Support\Facades\Mail;

class Send__Model__Receipt
{
    public function handle(__Model__Created $event): void
    {
        Mail::to($event->email)->send(new __Model__Receipt($event->__model__Id));
    }
}
