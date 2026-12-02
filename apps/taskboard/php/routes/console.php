<?php

use App\Jobs\SendDueReminders;
use App\Jobs\SendWeeklyDigests;
use Illuminate\Support\Facades\Schedule;

Schedule::job(new SendDueReminders)->dailyAt('08:00')->timezone('UTC');
Schedule::job(new SendWeeklyDigests)->weeklyOn(1, '08:00')->timezone('UTC');
