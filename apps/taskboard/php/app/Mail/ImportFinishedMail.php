<?php

namespace App\Mail;

use App\Models\Project;
use Illuminate\Bus\Queueable;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Queue\SerializesModels;

class ImportFinishedMail extends Mailable
{
    use Queueable, SerializesModels;

    /**
     * @param  list<array{line: int, message: string}>  $problems
     */
    public function __construct(public Project $project, public int $created, public array $problems) {}

    public function envelope(): Envelope
    {
        return new Envelope(
            subject: "Your {$this->project->key} task import finished",
        );
    }

    public function content(): Content
    {
        return new Content(
            markdown: 'mail.import-finished',
            with: ['url' => route('projects.tasks.index', $this->project)],
        );
    }
}
