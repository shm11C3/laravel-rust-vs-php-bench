<?php

namespace Tests\Feature\Jobs;

use App\Jobs\SendWeeklyDigests;
use App\Mail\WeeklyDigestMail;
use App\Models\Organization;
use App\Models\TimeEntry;
use App\Models\User;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Mail;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class SendWeeklyDigestsTest extends TestCase
{
    #[Test]
    public function people_who_logged_time_last_week_get_their_totals_per_project(): void
    {
        Mail::fake();
        Carbon::setTestNow('2026-12-07 08:00:00'); // Monday
        $organization = Organization::factory()->create();
        $website = $this->taskIn($this->projectIn($organization, ['key' => 'WEB', 'name' => 'Website']));
        $operations = $this->taskIn($this->projectIn($organization, ['key' => 'OPS', 'name' => 'Operations']));
        $ada = User::factory()->create();
        $bob = User::factory()->create();

        TimeEntry::factory()->for($website)->for($ada)->create(['spent_on' => '2026-11-30', 'minutes' => 60]);
        TimeEntry::factory()->for($website)->for($ada)->create(['spent_on' => '2026-12-01', 'minutes' => 30]);
        TimeEntry::factory()->for($operations)->for($ada)->create(['spent_on' => '2026-12-06', 'minutes' => 90]);
        TimeEntry::factory()->for($website)->for($ada)->create(['spent_on' => '2026-11-29', 'minutes' => 500]);
        TimeEntry::factory()->for($website)->for($ada)->create(['spent_on' => '2026-12-07', 'minutes' => 500]);
        TimeEntry::factory()->for($website)->for($bob)->create(['spent_on' => '2026-11-29', 'minutes' => 45]);

        (new SendWeeklyDigests)->handle();

        Mail::assertSent(WeeklyDigestMail::class, 1);
        Mail::assertSent(WeeklyDigestMail::class, fn (WeeklyDigestMail $mail) => $mail->hasTo($ada->email)
            && $mail->weekStart->toDateString() === '2026-11-30'
            && $mail->totalMinutes === 180
            && $mail->projects === [
                ['key' => 'OPS', 'name' => 'Operations', 'minutes' => 90],
                ['key' => 'WEB', 'name' => 'Website', 'minutes' => 90],
            ]);
    }
}
