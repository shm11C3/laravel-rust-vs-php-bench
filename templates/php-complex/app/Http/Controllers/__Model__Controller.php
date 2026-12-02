<?php

namespace App\Http\Controllers;

use App\Events\__Model__Created;
use App\Http\Requests\__Model__Request;
use App\Jobs\Sync__Model__;
use App\Models\__Model__;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class __Model__Controller extends Controller
{
    public function index(): Response
    {
        return Inertia::render('__Models__/Index', [
            '__models__' => __Model__::latest()->get(),
        ]);
    }

    public function create(): Response
    {
        return Inertia::render('__Models__/Create');
    }

    public function store(__Model__Request $request): RedirectResponse
    {
        $__model__ = __Model__::create([
            ...$request->validated(),
            'user_id' => $request->user()->id,
        ]);

        __Model__Created::dispatch($__model__->id, $request->user()->email);
        Sync__Model__::dispatch($__model__);

        return redirect()->route('__models__.show', $__model__);
    }

    public function show(__Model__ $__model__): Response
    {
        return Inertia::render('__Models__/Show', ['__model__' => $__model__]);
    }

    public function edit(__Model__ $__model__): Response
    {
        return Inertia::render('__Models__/Edit', ['__model__' => $__model__]);
    }

    public function update(__Model__Request $request, __Model__ $__model__): RedirectResponse
    {
        Gate::authorize('update', $__model__);

        $__model__->update($request->validated());

        return redirect()->route('__models__.show', $__model__);
    }

    public function destroy(__Model__ $__model__): RedirectResponse
    {
        Gate::authorize('delete', $__model__);

        $__model__->delete();

        return redirect()->route('__models__.index');
    }
}
