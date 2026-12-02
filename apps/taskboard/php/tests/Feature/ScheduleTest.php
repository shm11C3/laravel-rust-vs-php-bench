<?php

namespace Tests\Feature;

use App\Jobs\SendDueReminders;
use App\Jobs\SendWeeklyDigests;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Queue;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ScheduleTest extends TestCase
{
    #[Test]
    public function reminders_run_every_morning_and_digests_on_monday_mornings(): void
    {
        Queue::fake();

        Carbon::setTestNow('2026-12-07 08:00:00'); // Monday
        $this->artisan('schedule:run')->assertSuccessful();

        Queue::assertPushed(SendDueReminders::class, 1);
        Queue::assertPushed(SendWeeklyDigests::class, 1);

        Carbon::setTestNow('2026-12-08 08:00:00');
        $this->artisan('schedule:run')->assertSuccessful();

        Queue::assertPushed(SendDueReminders::class, 2);
        Queue::assertPushed(SendWeeklyDigests::class, 1);

        Carbon::setTestNow('2026-12-08 09:00:00');
        $this->artisan('schedule:run')->assertSuccessful();

        Queue::assertPushed(SendDueReminders::class, 2);
    }
}
