<?php

namespace App\Http\Requests;

use App\Models\AutomationRule;
use App\Models\Organization;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;

class UpdateAutomationRuleRequest extends StoreAutomationRuleRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('update', $this->automationRule());
    }

    protected function organization(): Organization
    {
        return $this->automationRule()->organization;
    }

    private function automationRule(): AutomationRule
    {
        return $this->route('automation_rule');
    }
}
