<?php

declare(strict_types=1);

/**
 * Conformance fixture generator for laravel-rust-credit-card (and its Go sibling).
 *
 * Runs every case in ../cases/*.json through the pinned laravel-validation-rules/credit-card
 * package and Laravel's Illuminate validator, recording only observed outputs (booleans,
 * brand metadata, error categories and message keys — never raw PAN-bearing exception text).
 */

require __DIR__ . '/vendor/autoload.php';
require_once __DIR__ . '/coerce.php';

use Carbon\Carbon;
use Illuminate\Container\Container;
use Illuminate\Support\Facades\Facade;
use Illuminate\Support\Facades\Validator;
use Illuminate\Translation\ArrayLoader;
use Illuminate\Translation\Translator;
use Illuminate\Validation\Factory as ValidatorFactory;
use LVR\CreditCard\CardCvc;
use LVR\CreditCard\CardExpirationDate;
use LVR\CreditCard\CardExpirationMonth;
use LVR\CreditCard\CardExpirationYear;
use LVR\CreditCard\CardNumber;
use LVR\CreditCard\Cards\AmericanExpress;
use LVR\CreditCard\Cards\Card;
use LVR\CreditCard\Cards\Dankort;
use LVR\CreditCard\Cards\DinersClub;
use LVR\CreditCard\Cards\Discovery;
use LVR\CreditCard\Cards\Elo;
use LVR\CreditCard\Cards\Forbrugsforeningen;
use LVR\CreditCard\Cards\Hipercard;
use LVR\CreditCard\Cards\Jcb;
use LVR\CreditCard\Cards\Maestro;
use LVR\CreditCard\Cards\Mastercard;
use LVR\CreditCard\Cards\Mir;
use LVR\CreditCard\Cards\Troy;
use LVR\CreditCard\Cards\UnionPay;
use LVR\CreditCard\Cards\Visa;
use LVR\CreditCard\Cards\VisaElectron;
use LVR\CreditCard\Contracts\CreditCard as CreditCardContract;
use LVR\CreditCard\Exceptions\CreditCardCharactersException;
use LVR\CreditCard\Exceptions\CreditCardChecksumException;
use LVR\CreditCard\Exceptions\CreditCardCvcException;
use LVR\CreditCard\Exceptions\CreditCardException;
use LVR\CreditCard\Exceptions\CreditCardExpirationDateException;
use LVR\CreditCard\Exceptions\CreditCardLengthException;
use LVR\CreditCard\Exceptions\CreditCardNameException;
use LVR\CreditCard\Exceptions\CreditCardPatternException;
use LVR\CreditCard\Exceptions\CreditCardTypeException;
use LVR\CreditCard\ExpirationDateValidator;
use LVR\CreditCard\Factory;

date_default_timezone_set('UTC');

$container = new Container();
$translator = new Translator(new ArrayLoader(), 'en');
$container->instance('translator', $translator);
$container->instance('validator', new ValidatorFactory($translator, $container));
Container::setInstance($container);
Facade::setFacadeApplication($container);

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true, flags: JSON_THROW_ON_ERROR);
$allVersions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $allVersions[$package['name']] = $package['version'];
}
$keyPackages = [
    'laravel-validation-rules/credit-card',
    'laravel/framework',
    'nesbot/carbon',
];
$packages = [];
foreach ($keyPackages as $pkg) {
    if (isset($allVersions[$pkg])) {
        $packages[$pkg] = $allVersions[$pkg];
    }
}
ksort($packages);

$provenance = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'packages' => $packages,
];

$brandClasses = [
    'dankort' => Dankort::class,
    'forbrugsforeningen' => Forbrugsforeningen::class,
    'maestro' => Maestro::class,
    'visaelectron' => VisaElectron::class,
    'elo' => Elo::class,
    'amex' => AmericanExpress::class,
    'dinersclub' => DinersClub::class,
    'discover' => Discovery::class,
    'jcb' => Jcb::class,
    'hipercard' => Hipercard::class,
    'mastercard' => Mastercard::class,
    'unionpay' => UnionPay::class,
    'visa' => Visa::class,
    'mir' => Mir::class,
    'troy' => Troy::class,
];

$caseFiles = glob($casesDir . '/*.json') ?: [];
sort($caseFiles);

$manifestFiles = [
    'manifest.json' => 'Provenance and file index for generated conformance fixtures.',
    'differences.json' => 'Hand-maintained list of fixture cases where both ports deliberately differ from PHP.',
];
$seenIds = [];
$totalCount = 0;

foreach ($caseFiles as $file) {
    $group = basename($file, '.json');
    $doc = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $outCases = [];
    foreach ($doc['cases'] as $case) {
        $id = $case['id'];
        if (isset($seenIds[$id])) {
            throw new RuntimeException("Duplicate case id: {$id}");
        }
        $seenIds[$id] = true;
        $result = runCase($case, $brandClasses);
        $outCases[] = [
            'id' => $id,
            'ability' => $case['ability'],
            'op' => $case['op'],
            'input' => $case['input'],
            'php' => $result,
        ];
        $totalCount++;
    }

    $fixture = [
        'generated_by' => $provenance,
        'group' => $group,
        'cases' => $outCases,
    ];
    $json = json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n";
    file_put_contents("{$outDir}/{$group}.json", $json);
    $manifestFiles["{$group}.json"] = $doc['description'] ?? "Generated fixtures for {$group}.";
}

ksort($manifestFiles);
$manifest = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'packages' => $packages,
    'system_year_century' => substr(date('Y'), 0, 2),
    'case_count' => $totalCount,
    'files' => $manifestFiles,
];
file_put_contents(
    "{$outDir}/manifest.json",
    json_encode($manifest, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n"
);

/**
 * Decode a tagged JSON value into a native PHP value.
 *
 * @param array<string, mixed> $tagged
 */
function decodeValue(array $tagged): mixed
{
    return match ($tagged['kind']) {
        'string' => (string) $tagged['value'],
        'int' => (int) $tagged['value'],
        'float' => (float) $tagged['value'],
        'bool' => (bool) $tagged['value'],
        'null' => null,
        'array' => array_map(
            static fn ($item) => is_array($item) && isset($item['kind']) ? decodeValue($item) : $item,
            $tagged['value']
        ),
        default => throw new InvalidArgumentException("Unknown value kind: {$tagged['kind']}"),
    };
}

function classifyCardThrowable(Throwable $e): string
{
    if ($e instanceof CreditCardCharactersException) {
        return 'characters';
    }
    if ($e instanceof CreditCardLengthException) {
        return 'length';
    }
    if ($e instanceof CreditCardChecksumException) {
        return 'checksum';
    }
    if ($e instanceof CreditCardPatternException) {
        return 'pattern';
    }
    if ($e instanceof CreditCardTypeException) {
        return 'type';
    }
    if ($e instanceof CreditCardNameException) {
        return 'name';
    }
    if ($e instanceof CreditCardCvcException) {
        return 'cvc_config';
    }
    if ($e instanceof CreditCardExpirationDateException) {
        return 'expiration_config';
    }
    if ($e instanceof CreditCardException) {
        return match ($e->getMessage()) {
            'Card not found.' => 'card_not_found',
            'Card number must be a string.' => 'invalid_type',
            'Card number is not set' => 'empty',
            default => 'card_exception',
        };
    }
    if ($e instanceof ValueError) {
        return 'php_value_error';
    }
    if ($e instanceof TypeError) {
        return 'php_type_error';
    }
    return 'php_error';
}

/**
 * @param array<string, mixed> $spec
 */
function buildRule(array $spec): mixed
{
    return match ($spec['rule']) {
        'required' => 'required',
        'nullable' => 'nullable',
        'card_number' => new CardNumber(),
        'card_cvc' => new CardCvc(decodeValue($spec['card_number'])),
        'card_expiration_year' => new CardExpirationYear(decodeValue($spec['month'])),
        'card_expiration_month' => new CardExpirationMonth(decodeValue($spec['year'])),
        'card_expiration_date' => new CardExpirationDate((string) $spec['format']),
        default => throw new InvalidArgumentException("Unknown rule: {$spec['rule']}"),
    };
}

/**
 * @param array<string, mixed> $case
 * @param array<string, class-string<Card>> $brandClasses
 * @return array<string, mixed>
 */
function runCase(array $case, array $brandClasses): array
{
    $input = $case['input'];
    $now = $input['now'] ?? null;
    if (is_string($now)) {
        Carbon::setTestNow(Carbon::parse($now, 'UTC'));
    } else {
        Carbon::setTestNow();
    }

    try {
        return match ($case['op']) {
            'brand_metadata' => (static function () use ($input, $brandClasses): array {
                $cls = $brandClasses[$input['brand']];
                $card = new $cls();
                $pattern = new ReflectionProperty($cls, 'pattern');
                return [
                    'type' => $card->type(),
                    'name' => $card->name(),
                    'brand' => $card->brand(),
                    'implements_contract' => in_array(CreditCardContract::class, class_implements($cls), true),
                    'pattern_is_public_static' => $pattern->isPublic() && $pattern->isStatic(),
                ];
            })(),

            'card_custom' => (static function () use ($input): array {
                // A custom card definition, as an application would supply one by extending the base card class.
                $definition = [
                    'type' => 'credit',
                    'name' => 'demo',
                    'pattern' => '/^9900/',
                    'number_lengths' => [16],
                    'cvc_lengths' => [3],
                    'checksum' => true,
                ];
                $definition = array_merge($definition, match ($input['mode']) {
                    'missing_type' => ['type' => null],
                    'bad_type' => ['type' => 'prepaid'],
                    'missing_name' => ['name' => null],
                    'name_not_string' => ['name' => 123],
                    'missing_pattern' => ['pattern' => null],
                    'pattern_not_string' => ['pattern' => 123],
                    'missing_number_lengths' => ['number_lengths' => null],
                    'missing_cvc_lengths' => ['cvc_lengths' => null],
                    'missing_checksum_flag' => ['checksum' => null],
                    'valid_debit' => ['type' => 'debit'],
                    'valid_credit' => [],
                    'display_brand_absent' => [],
                    default => throw new InvalidArgumentException("Unknown card_custom mode: {$input['mode']}"),
                });
                try {
                    $card = new class ($definition) extends Card {
                        public static $pattern;
                        protected $type;
                        protected $name;
                        protected $brand;
                        protected $number_length;
                        protected $cvc_length;
                        protected $checksum_test;

                        public function __construct(array $definition)
                        {
                            $this->type = $definition['type'];
                            $this->name = $definition['name'];
                            self::$pattern = $definition['pattern'];
                            $this->number_length = $definition['number_lengths'];
                            $this->cvc_length = $definition['cvc_lengths'];
                            $this->checksum_test = $definition['checksum'];
                            parent::__construct();
                        }
                    };
                    return [
                        'ok' => true,
                        'type' => $card->type(),
                        'name' => $card->name(),
                        'brand' => $card->brand(),
                    ];
                } catch (Throwable $e) {
                    return ['ok' => false, 'error' => classifyCardThrowable($e)];
                }
            })(),

            'factory_make' => (static function () use ($input): array {
                try {
                    $card = Factory::makeFromNumber(decodeValue($input['value']));
                    return [
                        'ok' => true,
                        'type' => $card->type(),
                        'name' => $card->name(),
                        'brand' => $card->brand(),
                    ];
                } catch (Throwable $e) {
                    return [
                        'ok' => false,
                        'error' => classifyCardThrowable($e),
                    ];
                }
            })(),

            'card_direct' => (static function () use ($input, $brandClasses): array {
                $cls = $brandClasses[$input['brand']];
                try {
                    $card = (new $cls())->setCardNumber((string) decodeValue($input['value']));
                    $valid = $card->isValidCardNumber();
                    return [
                        'ok' => $valid,
                        'type' => $card->type(),
                        'name' => $card->name(),
                        'brand' => $card->brand(),
                    ];
                } catch (Throwable $e) {
                    return [
                        'ok' => false,
                        'error' => classifyCardThrowable($e),
                    ];
                }
            })(),

            'card_construct_state' => (static function () use ($input, $brandClasses): array {
                $cls = $brandClasses[$input['brand']];
                $mode = $input['mode'];
                if ($mode === 'empty') {
                    $card = new $cls();
                    try {
                        return ['is_valid_after' => $card->isValidCardNumber()];
                    } catch (Throwable $e) {
                        return ['is_valid_after' => false, 'error' => classifyCardThrowable($e)];
                    }
                }
                if ($mode === 'construct_arg') {
                    try {
                        $card = new $cls((string) decodeValue($input['value']));
                        $valid = $card->isValidCardNumber();
                        return ['construct_ok' => true, 'is_valid_after' => $valid];
                    } catch (Throwable $e) {
                        return ['construct_ok' => false, 'error' => classifyCardThrowable($e)];
                    }
                }
                if ($mode === 'failed_pattern_retains_state') {
                    $card = (new $cls())->setCardNumber((string) decodeValue($input['initial']));
                    $setErr = null;
                    try {
                        $card->setCardNumber((string) decodeValue($input['second']));
                    } catch (Throwable $e) {
                        $setErr = classifyCardThrowable($e);
                    }
                    try {
                        $after = $card->isValidCardNumber();
                        return ['second_error' => $setErr, 'is_valid_after' => $after];
                    } catch (Throwable $e) {
                        return [
                            'second_error' => $setErr,
                            'is_valid_after' => false,
                            'after_error' => classifyCardThrowable($e),
                        ];
                    }
                }
                throw new InvalidArgumentException("Unknown card_construct_state mode: {$mode}");
            })(),

            'card_cvc_direct' => (static function () use ($input, $brandClasses): array {
                if (isset($input['brand'])) {
                    $cls = $brandClasses[$input['brand']];
                    $card = new $cls();
                    return ['valid' => $card->isValidCvc(decodeValue($input['cvc']))];
                }
                try {
                    $card = Factory::makeFromNumber(decodeValue($input['card_number']));
                    return ['valid' => $card->isValidCvc(decodeValue($input['cvc']))];
                } catch (Throwable $e) {
                    return ['valid' => false, 'error' => classifyCardThrowable($e)];
                }
            })(),

            'card_cvc_length' => (static function () use ($input): array {
                $cvc = decodeValue($input['cvc']);
                if (array_key_exists('lengths', $input)) {
                    $valid = Card::isValidCvcLength($cvc, $input['lengths']);
                } else {
                    $valid = Card::isValidCvcLength($cvc);
                }
                return ['valid' => $valid];
            })(),

            'expiration_validate' => (static function () use ($input): array {
                try {
                    $valid = ExpirationDateValidator::validate(
                        decodeValue($input['year']),
                        decodeValue($input['month'])
                    );
                    return ['valid' => $valid];
                } catch (Throwable $e) {
                    return ['valid' => false, 'error' => classifyCardThrowable($e)];
                }
            })(),

            'expiration_validate_coerced' => (static function () use ($input): array {
                try {
                    return ['valid' => conformance_validate_expiration(
                        decodeValue($input['year']),
                        decodeValue($input['month'])
                    )];
                } catch (Throwable $e) {
                    return ['valid' => false, 'error' => classifyCardThrowable($e)];
                }
            })(),

            'rule_direct' => (static function () use ($input): array {
                $rule = buildRule($input['rule']);
                try {
                    $passes = $rule->passes('field', decodeValue($input['value']));
                    return [
                        'passes' => $passes,
                        'message' => $passes ? null : $rule->message(),
                    ];
                } catch (Throwable $e) {
                    return [
                        'passes' => false,
                        'error' => classifyCardThrowable($e),
                    ];
                }
            })(),

            'rule_reuse' => (static function () use ($input): array {
                $rule = buildRule($input['rule']);
                $steps = [];
                foreach ($input['values'] as $tagged) {
                    $passes = $rule->passes('field', decodeValue($tagged));
                    $steps[] = [
                        'passes' => $passes,
                        'message' => $rule->message(),
                    ];
                }
                return ['steps' => $steps];
            })(),

            'validator_make' => (static function () use ($input): array {
                $data = [];
                foreach ($input['data'] as $field => $tagged) {
                    $data[$field] = decodeValue($tagged);
                }
                $rules = [];
                foreach ($input['rules'] as $field => $ruleSpecs) {
                    $rules[$field] = array_map(static fn (array $spec) => buildRule($spec), $ruleSpecs);
                }
                $validator = Validator::make($data, $rules);
                $passes = $validator->passes();
                $errors = [];
                if (!$passes) {
                    foreach ($validator->errors()->toArray() as $field => $messages) {
                        $errors[$field] = array_values($messages);
                    }
                    ksort($errors);
                }
                return [
                    'passes' => $passes,
                    'errors' => $errors,
                ];
            })(),

            'rule_constants' => (static function (): array {
                return [
                    'CardNumber::MSG_CARD_INVALID' => CardNumber::MSG_CARD_INVALID,
                    'CardNumber::MSG_CARD_PATTER_INVALID' => CardNumber::MSG_CARD_PATTER_INVALID,
                    'CardNumber::MSG_CARD_LENGTH_INVALID' => CardNumber::MSG_CARD_LENGTH_INVALID,
                    'CardNumber::MSG_CARD_CHECKSUM_INVALID' => CardNumber::MSG_CARD_CHECKSUM_INVALID,
                    'CardCvc::MSG_CARD_CVC_INVALID' => CardCvc::MSG_CARD_CVC_INVALID,
                    'CardExpirationYear::MSG_CARD_EXPIRATION_YEAR_INVALID' => CardExpirationYear::MSG_CARD_EXPIRATION_YEAR_INVALID,
                    'CardExpirationMonth::MSG_CARD_EXPIRATION_MONTH_INVALID' => CardExpirationMonth::MSG_CARD_EXPIRATION_MONTH_INVALID,
                    'CardExpirationDate::MSG_CARD_EXPIRATION_DATE_INVALID' => CardExpirationDate::MSG_CARD_EXPIRATION_DATE_INVALID,
                    'CardExpirationDate::MSG_CARD_EXPIRATION_DATE_FORMAT_INVALID' => CardExpirationDate::MSG_CARD_EXPIRATION_DATE_FORMAT_INVALID,
                ];
            })(),

            default => throw new InvalidArgumentException("Unknown op: {$case['op']}"),
        };
    } finally {
        Carbon::setTestNow();
    }
}
