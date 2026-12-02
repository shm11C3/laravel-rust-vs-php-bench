<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

/**
 * Deleted accounts leave their reported tasks behind without a reporter.
 */
return new class extends Migration
{
    public function up(): void
    {
        Schema::table('tasks', function (Blueprint $table) {
            $table->dropForeign(['reporter_id']);
            $table->foreignId('reporter_id')->nullable()->change();
            $table->foreign('reporter_id')->references('id')->on('users')->nullOnDelete();
        });
    }

    public function down(): void
    {
        Schema::table('tasks', function (Blueprint $table) {
            $table->dropForeign(['reporter_id']);
            $table->foreignId('reporter_id')->nullable(false)->change();
            $table->foreign('reporter_id')->references('id')->on('users');
        });
    }
};
