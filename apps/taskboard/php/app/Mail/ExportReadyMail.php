<?php

namespace App\Mail;

use App\Models\Project;
use Illuminate\Bus\Queueable;
use Illuminate\Mail\Attachment;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Queue\SerializesModels;

class ExportReadyMail extends Mailable
{
    use Queueable, SerializesModels;

    public function __construct(public Project $project, public string $path) {}

    public function envelope(): Envelope
    {
        return new Envelope(
            subject: "Your {$this->project->key} task export is ready",
        );
    }

    public function content(): Content
    {
        return new Content(
            markdown: 'mail.export-ready',
            with: ['filename' => basename($this->path)],
        );
    }

    /**
     * @return list<Attachment>
     */
    public function attachments(): array
    {
        return [
            Attachment::fromStorageDisk('local', $this->path)->withMime('text/csv'),
        ];
    }
}
