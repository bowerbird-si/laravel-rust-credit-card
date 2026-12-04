<?php

/**
 * Calls into the pinned package from a file without `strict_types`, the way most applications do,
 * so PHP's argument coercion applies. generate.php itself is strict.
 */

use LVR\CreditCard\ExpirationDateValidator;

require_once __DIR__ . '/vendor/autoload.php';

function conformance_validate_expiration(mixed $year, mixed $month): bool
{
    return ExpirationDateValidator::validate($year, $month);
}
