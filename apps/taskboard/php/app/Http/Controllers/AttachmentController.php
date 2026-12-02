<?php

namespace App\Http\Controllers;

use App\Events\AttachmentUploaded;
use App\Http\Requests\StoreAttachmentRequest;
use App\Models\Attachment;
use App\Models\Task;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use Symfony\Component\HttpFoundation\StreamedResponse;

class AttachmentController extends Controller
{
    public function store(StoreAttachmentRequest $request, Task $task): RedirectResponse
    {
        $file = $request->file('file');
        $filename = $file->getClientOriginalName();

        $attachment = $task->attachments()->create([
            'user_id' => $request->user()->id,
            'filename' => $filename,
            'path' => $file->storeAs("attachments/{$task->id}", Str::random(16).'-'.$filename, 'local'),
            'mime' => $file->getMimeType() ?: $file->getClientMimeType() ?: 'application/octet-stream',
            'size' => $file->getSize(),
        ]);

        AttachmentUploaded::dispatch($attachment);

        return redirect()->route('tasks.show', $task)->with('success', 'File attached.');
    }

    public function show(Attachment $attachment): StreamedResponse
    {
        Gate::authorize('view', $attachment);

        return Storage::disk('local')->download($attachment->path, $attachment->filename);
    }

    public function destroy(Attachment $attachment): RedirectResponse
    {
        Gate::authorize('delete', $attachment);

        $attachment->delete();
        Storage::disk('local')->delete($attachment->path);

        return redirect()->route('tasks.show', $attachment->task_id)->with('success', 'Attachment deleted.');
    }
}
