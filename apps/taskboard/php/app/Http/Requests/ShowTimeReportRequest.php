<?php

namespace App\Http\Requests;

use Carbon\CarbonImmutable;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Validator;

/**
 * The report period: by default the 28 days ending today, and never longer than 366 days.
 */
class ShowTimeReportRequest extends FormRequest
{
    public const DEFAULT_DAYS = 28;

    public const MAX_DAYS = 366;

    public function authorize(): Response
    {
        return Gate::inspect('viewReports', $this->route('project'));
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'from' => ['nullable', 'date_format:Y-m-d'],
            'to' => ['nullable', 'date_format:Y-m-d'],
        ];
    }

    /**
     * @return list<callable(Validator): void>
     */
    public function after(): array
    {
        return [
            function (Validator $validator) {
                if ($validator->errors()->hasAny(['from', 'to'])) {
                    return;
                }

                if ($this->to()->lt($this->from())) {
                    $validator->errors()->add('to', 'The end date must not be before the start date.');
                } elseif ($this->from()->diffInDays($this->to()) + 1 > static::MAX_DAYS) {
                    $validator->errors()->add('to', 'The period cannot be longer than '.static::MAX_DAYS.' days.');
                }
            },
        ];
    }

    public function from(): CarbonImmutable
    {
        $from = $this->query('from');

        return is_string($from) ? CarbonImmutable::parse($from) : $this->to()->subDays(static::DEFAULT_DAYS - 1);
    }

    public function to(): CarbonImmutable
    {
        $to = $this->query('to');

        return is_string($to) ? CarbonImmutable::parse($to) : CarbonImmutable::parse($this->user()->today()->toDateString());
    }
}
