<?php

/**
 * Random arguments for the constructor of each operator class of the
 * builder, with the encoded result or the exception.
 *
 *     php oracle/recorders/builder.php [cases for each class] [seed]
 */

declare(strict_types=1);

use MongoDB\BSON;
use MongoDB\Builder\BuilderEncoder;
use MongoDB\Builder\Expression;
use MongoDB\Builder\Pipeline;
use MongoDB\Builder\Type\Optional;
use MongoDB\Builder\Type\Sort;
use MongoDB\Builder\Type\TimeUnit;
use MongoDB\Model\BSONArray;

$root = is_dir('/oracle/vendor/mongodb/mongodb') ? '/oracle/vendor/mongodb/mongodb' : dirname(__DIR__, 2) . '/upstream/mongodb/mongodb';
spl_autoload_register(static function (string $class) use ($root): void {
    if (str_starts_with($class, 'MongoDB\\') && is_file($file = $root . '/src/' . strtr(substr($class, 8), '\\', '/') . '.php')) {
        require $file;
    }
});
require_once $root . '/src/functions.php';

$count = (int) ($argv[1] ?? 2);
mt_srand((int) ($argv[2] ?? 1));

$classes = [];
foreach (['Accumulator', 'Expression', 'Query', 'Search', 'Stage', 'Update'] as $family) {
    foreach (glob("$root/src/Builder/$family/*.php") as $file) {
        $class = "MongoDB\\Builder\\$family\\" . basename($file, '.php');
        if (class_exists($class) && is_a($class, MongoDB\Builder\Type\OperatorInterface::class, true)) {
            $classes[] = $class;
        }
    }
}

/** @param list<mixed> $values */
function pick(array $values): mixed
{
    return $values[mt_rand(0, count($values) - 1)];
}

/** @return array{mixed, mixed} a value and its description */
function value(int $depth): array
{
    global $classes;
    switch ($depth > 2 ? mt_rand(0, 11) : mt_rand(0, 24)) {
        case 0:
            return [null, null];
        case 1:
            return array_fill(0, 2, pick([true, false]));
        case 2:
        case 3:
            return array_fill(0, 2, pick([0, 1, -5, 42, 5000000000]));
        case 4:
            $float = pick([0.5, 1.0, -2.25]);

            return [$float, ['float' => (string) $float]];
        case 5:
        case 6:
            return array_fill(0, 2, pick(['', 'a', 'foo.bar', '1']));
        case 7:
        case 8:
        case 9:
            return array_fill(0, 2, pick(['$a', '$$ROOT', '$b.c']));
        case 10:
            return [Optional::Undefined, ['enum' => 'Undefined']];
        case 11:
            $case = pick([...Sort::cases(), TimeUnit::Day, TimeUnit::Millisecond]);

            return [$case, ['enum' => $case->name]];
        case 12:
        case 13:
        case 14:
            [$array, $items] = items(mt_rand(0, 3), $depth, pick(['list', 'list', 'map', 'mixed', 'operator']));

            return [$array, ['array' => $items]];
        case 15:
            [$array, $items] = items(mt_rand(0, 2), $depth, 'map');

            return [(object) $array, ['object' => $items]];
        case 16:
            $path = pick(['array', 'int', 'string', 'date', 'number', 'object', 'bool']) . 'FieldPath';

            return [Expression::$path('x.y'), ['path' => $path]];
        case 17:
            return [Expression::variable('v'), ['path' => 'variable']];
        case 18:
            $bson = pick(['Int64', 'Decimal128', 'ObjectId', 'Regex', 'Binary', 'UTCDateTime', 'Javascript', 'Timestamp', 'Document', 'PackedArray', 'BSONArray']);

            return [match ($bson) {
                'Int64' => new BSON\Int64(7),
                'Decimal128' => new BSON\Decimal128('1.5'),
                'ObjectId' => new BSON\ObjectId('573a1396f29313caabce4a9a'),
                'Regex' => new BSON\Regex('^a', 'i'),
                'Binary' => new BSON\Binary('abc', 0),
                'UTCDateTime' => new BSON\UTCDateTime(1000),
                'Javascript' => new BSON\Javascript('f()'),
                'Timestamp' => new BSON\Timestamp(1, 2),
                'Document' => BSON\Document::fromPHP(['a' => 1]),
                'PackedArray' => BSON\PackedArray::fromPHP(['$a', 2]),
                'BSONArray' => new BSONArray(['$a', '$b']),
            }, ['bson' => $bson]];
        case 19:
            [$array, $items] = items(mt_rand(0, 2), $depth, 'stages');
            try {
                return [new Pipeline(...$array), ['pipeline' => $items]];
            } catch (Throwable) {
                return [null, null];
            }
        default:
            for ($try = 0; $try < 20; $try++) {
                $class = pick($classes);
                [$array, $items] = arguments($class, $depth + 1);
                try {
                    return [new $class(...$array), ['class' => $class, 'arguments' => $items]];
                } catch (Throwable) {
                }
            }

            return [null, null];
    }
}

/** @return array{array<array-key, mixed>, list<array{mixed, mixed}>} */
function items(int $count, int $depth, string $kind): array
{
    $array = [];
    $items = [];
    for ($index = 0; $index < $count; $index++) {
        $key = match ($kind) {
            'list', 'stages' => $index,
            'map' => pick(['a', 'b', 'c.d', '$x']),
            'operator' => pick(['$eq', '$gt', '$ne']),
            'mixed' => pick([$index, 'k' . $index]),
        };
        [$value, $description] = $kind === 'stages' ? stage($depth) : value($depth + 1);
        if (array_key_exists($key, $array)) {
            continue;
        }
        $array[$key] = $value;
        $items[] = [$key, $description];
    }

    return [$array, $items];
}

function stage(int $depth): array
{
    [$value, $description] = value($depth + 1);

    return [['$x' => $value], ['array' => [['$x', $description]]]];
}

/** Likes values of the parameter's type. */
function typed(ReflectionParameter $parameter, int $depth): array
{
    $types = explode('|', (string) $parameter->getType());
    for ($try = 0; $try < 30; $try++) {
        [$value, $description] = value($depth);
        foreach ($types as $type) {
            if ($type === get_debug_type($value) || (is_object($value) && is_a($value, $type))) {
                return [$value, $description];
            }
        }
        if (mt_rand(0, 60) === 0) {
            break;
        }
    }

    return [$value, $description];
}

/** @return array{array<array-key, mixed>, list<array{mixed, mixed}>} */
function arguments(string $class, int $depth): array
{
    $array = [];
    $items = [];
    $named = false;
    foreach ((new ReflectionMethod($class, '__construct'))->getParameters() as $position => $parameter) {
        if ($parameter->isVariadic()) {
            $positional = str_contains(file_get_contents((new ReflectionClass($class))->getFileName()), 'to be a list (array)');
            for ($index = mt_rand(mt_rand(0, 8) === 0 ? 0 : 1, 3); $index > 0; $index--) {
                [$value, $description] = typed($parameter, $depth);
                $key = ($positional xor mt_rand(0, 25) === 0) && ! $named ? count($array) : 'n' . $index;
                $named = $named || is_string($key);
                $array[$key] = $value;
                $items[] = [$key, $description];
            }
            continue;
        }
        if ($parameter->isOptional() && mt_rand(0, 2) > 0 || mt_rand(0, 60) === 0) {
            $named = true;
            continue;
        }
        [$value, $description] = typed($parameter, $depth);
        $named = $named || mt_rand(0, 15) === 0;
        $key = $named ? $parameter->getName() : $position;
        $array[$key] = $value;
        $items[] = [$key, $description];
    }

    return [$array, $items];
}

$lines = [];
foreach ($classes as $class) {
    for ($case = 0; $case < $count; $case++) {
        [$array, $items] = arguments($class, 0);
        try {
            $operator = new $class(...$array);
            $encoded = (new BuilderEncoder())->encode($operator);
            $result = ['json' => BSON\Document::fromPHP(['root' => $encoded])->toCanonicalExtendedJSON()];
        } catch (Throwable $exception) {
            $result = ['exception' => $exception::class, 'message' => preg_replace(['/, called in .*$/', '/ passed in \S+ on line \d+ and /'], ['', ' passed and '], $exception->getMessage())];
        }
        try {
            $lines[] = json_encode(['class' => $class, 'arguments' => $items] + $result, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
        } catch (JsonException) {
        }
    }
}
echo "[\n", implode(",\n", $lines), "\n]\n";
