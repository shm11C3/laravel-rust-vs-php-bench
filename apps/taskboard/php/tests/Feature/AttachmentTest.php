<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Events\AttachmentUploaded;
use App\Models\Attachment;
use App\Models\Organization;
use App\Models\Task;
use App\Models\User;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Storage;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class AttachmentTest extends TestCase
{
    private Organization $organization;

    private Task $task;

    private User $member;

    protected function setUp(): void
    {
        parent::setUp();

        Event::fake();
        Storage::fake('local');
        $this->organization = Organization::factory()->create();
        $this->task = $this->taskIn($this->projectIn($this->organization));
        $this->member = $this->memberOf($this->organization);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $attachment = Attachment::factory()->for($this->task)->create();

        $this->post("/tasks/{$this->task->id}/attachments", ['file' => UploadedFile::fake()->create('a.txt')])->assertRedirect('/login');
        $this->get("/attachments/{$attachment->id}")->assertRedirect('/login');
        $this->delete("/attachments/{$attachment->id}")->assertRedirect('/login');
    }

    #[Test]
    public function members_can_upload_files(): void
    {
        $file = UploadedFile::fake()->create('report final.pdf', 120, 'application/pdf');

        $this->actingAs($this->member)
            ->post("/tasks/{$this->task->id}/attachments", ['file' => $file])
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');

        $attachment = Attachment::sole();
        $this->assertSame('report final.pdf', $attachment->filename);
        $this->assertSame('application/pdf', $attachment->mime);
        $this->assertSame(120 * 1024, $attachment->size);
        $this->assertSame($this->member->id, $attachment->user_id);
        $this->assertMatchesRegularExpression("#^attachments/{$this->task->id}/[A-Za-z0-9]{16}-report final\\.pdf$#", $attachment->path);
        Storage::disk('local')->assertExists($attachment->path);
        Event::assertDispatched(AttachmentUploaded::class, fn (AttachmentUploaded $event) => $event->attachment->is($attachment));
    }

    #[Test]
    public function uploads_are_limited_to_ten_megabytes(): void
    {
        $this->actingAs($this->member)
            ->from("/tasks/{$this->task->id}")
            ->post("/tasks/{$this->task->id}/attachments", ['file' => UploadedFile::fake()->create('big.bin', 10241)])
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHasErrors('file');

        $this->actingAs($this->member)
            ->post("/tasks/{$this->task->id}/attachments", ['file' => 'not a file'])
            ->assertSessionHasErrors('file');

        $this->actingAs($this->member)
            ->post("/tasks/{$this->task->id}/attachments", ['file' => UploadedFile::fake()->create('ok.bin', 10240)])
            ->assertSessionHasNoErrors();

        $this->assertSame(1, Attachment::count());
    }

    #[Test]
    public function uploading_requires_write_access(): void
    {
        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->post("/tasks/{$this->task->id}/attachments", ['file' => UploadedFile::fake()->create('a.txt')])
            ->assertForbidden();
        $this->actingAs(User::factory()->create())
            ->post("/tasks/{$this->task->id}/attachments", ['file' => UploadedFile::fake()->create('a.txt')])
            ->assertNotFound();

        Event::assertNotDispatched(AttachmentUploaded::class);
    }

    #[Test]
    public function viewers_can_download_attachments(): void
    {
        Storage::disk('local')->put('attachments/1/abc-notes.txt', 'hello');
        $attachment = Attachment::factory()->for($this->task)->create(['path' => 'attachments/1/abc-notes.txt', 'filename' => 'notes.txt']);

        $response = $this->actingAs($this->memberOf($this->organization, Role::Guest))->get("/attachments/{$attachment->id}");

        $response->assertOk()->assertDownload('notes.txt');
        $this->assertSame('hello', $response->streamedContent());

        $this->actingAs(User::factory()->create())->get("/attachments/{$attachment->id}")->assertNotFound();
    }

    #[Test]
    public function uploaders_and_admins_can_delete_attachments(): void
    {
        Storage::disk('local')->put('attachments/1/a.txt', 'a');
        Storage::disk('local')->put('attachments/1/b.txt', 'b');
        $own = Attachment::factory()->for($this->task)->for($this->member, 'uploader')->create(['path' => 'attachments/1/a.txt']);
        $other = Attachment::factory()->for($this->task)->create(['path' => 'attachments/1/b.txt']);

        $this->actingAs($this->member)->delete("/attachments/{$other->id}")->assertForbidden();
        $this->actingAs(User::factory()->create())->delete("/attachments/{$other->id}")->assertNotFound();

        $this->actingAs($this->member)
            ->delete("/attachments/{$own->id}")
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');
        $this->assertModelMissing($own);
        Storage::disk('local')->assertMissing('attachments/1/a.txt');

        $this->actingAs($this->memberOf($this->organization, Role::Admin))->delete("/attachments/{$other->id}")->assertRedirect("/tasks/{$this->task->id}");
        $this->assertModelMissing($other);
        Storage::disk('local')->assertMissing('attachments/1/b.txt');
    }
}
