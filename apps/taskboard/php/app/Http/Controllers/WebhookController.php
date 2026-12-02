<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreWebhookRequest;
use App\Http\Requests\UpdateWebhookRequest;
use App\Models\Organization;
use App\Models\Webhook;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class WebhookController extends Controller
{
    public function index(Organization $organization): Response
    {
        Gate::authorize('viewAny', [Webhook::class, $organization]);

        return Inertia::render('Webhooks/Index', [
            'organization' => $organization,
            'webhooks' => $organization->webhooks()->with('recentDeliveries')->orderBy('id')->get(),
        ]);
    }

    public function store(StoreWebhookRequest $request, Organization $organization): RedirectResponse
    {
        $organization->webhooks()->create([
            ...$request->safe()->only(['url', 'events', 'enabled']),
            'secret' => Webhook::generateSecret(),
        ]);

        return redirect()->route('organizations.webhooks.index', $organization)->with('success', 'Webhook created.');
    }

    public function update(UpdateWebhookRequest $request, Webhook $webhook): RedirectResponse
    {
        $webhook->fill($request->safe()->only(['url', 'events', 'enabled']));

        if ($request->boolean('rotate_secret')) {
            $webhook->secret = Webhook::generateSecret();
        }

        $webhook->save();

        return redirect()->route('organizations.webhooks.index', $webhook->organization_id)->with('success', 'Webhook updated.');
    }

    public function destroy(Webhook $webhook): RedirectResponse
    {
        Gate::authorize('delete', $webhook);

        $webhook->delete();

        return redirect()->route('organizations.webhooks.index', $webhook->organization_id)->with('success', 'Webhook deleted.');
    }
}
