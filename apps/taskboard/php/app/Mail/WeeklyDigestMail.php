<?php

namespace App\Mail;

use App\Support\TimeReport;
use Carbon\CarbonImmutable;
use Illuminate\Bus\Queueable;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Queue\SerializesModels;

class WeeklyDigestMail extends Mailable
{
    use Queueable, SerializesModels;

    /**
     * @param  list<array{key: string, name: string, minutes: int}>  $projects  most minutes first
     */
    public function __construct(
        public CarbonImmutable $weekStart,
        public int $totalMinutes,
        public array $projects,
    ) {}

    public function envelope(): Envelope
    {
        return new Envelope(
            subject: 'Your week on Taskboard: '.TimeReport::format($this->totalMinutes),
        );
    }

    public function content(): Content
    {
        return new Content(
            markdown: 'mail.weekly-digest',
            with: [
                'weekEnd' => $this->weekStart->addDays(6),
                'total' => TimeReport::format($this->totalMinutes),
            ],
        );
    }
}
