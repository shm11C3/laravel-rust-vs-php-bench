<?php

namespace App\Mail;

use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;

class __Model__Receipt extends Mailable
{
    public function __construct(public int $__model__Id) {}

    public function envelope(): Envelope
    {
        return new Envelope(subject: "__Model__ #{$this->__model__Id} received");
    }

    public function content(): Content
    {
        return new Content(view: 'mail.__model__-receipt');
    }
}
