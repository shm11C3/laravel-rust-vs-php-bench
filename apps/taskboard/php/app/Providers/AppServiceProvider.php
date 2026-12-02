<?php

namespace App\Providers;

use App\Models\ApiToken;
use App\Models\User;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\RateLimiter;
use Illuminate\Support\ServiceProvider;

class AppServiceProvider extends ServiceProvider
{
    /**
     * Register any application services.
     */
    public function register(): void
    {
        //
    }

    /**
     * Bootstrap any application services.
     */
    public function boot(): void
    {
        Model::preventSilentlyDiscardingAttributes(! $this->app->isProduction());

        Auth::viaRequest('api-token', function (Request $request): ?User {
            $token = $request->bearerToken() === null ? null : ApiToken::findUsable($request->bearerToken());

            return $token?->user->withApiToken($token);
        });

        RateLimiter::for('api', fn (Request $request) => Limit::perMinute(60)
            ->by('api-token:'.$request->user()?->currentApiToken()?->id));
    }
}
