<?php

/**
 * Generates crates/mongodb/src/builder/operators/*.rs, the table of the
 * aggregation builder's operators, from upstream's own generated classes:
 *
 *     php oracle/builder.php <upstream/mongodb/mongodb> <output directory>
 *
 * Needs ext-mongodb (the parameter types name its classes). Fails on a
 * constructor with a statement that it does not know.
 */

declare(strict_types=1);

error_reporting(E_ALL);
set_error_handler(static function (int $severity, string $message, string $file, int $line): never {
    throw new ErrorException($message, 0, $severity, $file, $line);
});

[, $root, $output] = $argv;
spl_autoload_register(static function (string $class) use ($root): void {
    if (str_starts_with($class, 'MongoDB\\') && is_file($file = $root . '/src/' . strtr(substr($class, 8), '\\', '/') . '.php')) {
        require $file;
    }
});

const FAMILIES = ['Accumulator', 'Expression', 'Query', 'Search', 'Stage', 'Update'];
const KEYWORDS = ['match', 'mod', 'type', 'in', 'if', 'else', 'let', 'as', 'where', 'move', 'ref', 'loop', 'use', 'box'];

function snake(string $name): string
{
    if ($name === '_id') {
        return 'id';
    }
    $name = strtolower(preg_replace('/(?<=[a-z0-9])(?=[A-Z])/', '_', $name));

    return in_array($name, KEYWORDS, true) ? 'r#' . $name : $name;
}

/** @return array<string, list<string>> parameter name => the checks of the constructor, in order */
function checks(string $source, string $class): array
{
    if (! preg_match('/function __construct\((?:.*?)\)\s*\{(.*?)\n    \}/s', $source, $match)) {
        throw new LogicException('No constructor in ' . $class);
    }
    $body = trim(preg_replace(['#/\*\*.*?\*/#s', '/\s+/'], ['', ' '], $match[1]));
    $patterns = [
        'Expression' => 'if (is_string($X) && ! str_starts_with($X, \'$\')) { throw new InvalidArgumentException(\'Argument $X can be an expression, field paths and variable names must be prefixed by "$" or "$$".\'); }',
        'List' => 'if (is_array($X) && ! array_is_list($X)) { throw new InvalidArgumentException(\'Expected $X argument to be a list, got an associative array.\'); }',
        'NotEmpty' => 'if (\count($X) < 1) { throw new InvalidArgumentException(\sprintf(\'Expected at least %d values for $X, got %d.\', 1, \count($X))); }',
        'Positional' => 'if (! array_is_list($X)) { throw new InvalidArgumentException(\'Expected $X arguments to be a list (array), named arguments are not supported\'); }',
        'Named' => 'foreach($X as $key => $value) { if (! is_string($key)) { throw new InvalidArgumentException(\'Expected $X arguments to be a map (object), named arguments (<name>:<value>) or array unpacking ...[\\\'<name>\\\' => <value>] must be used\'); } }',
        '' => '$X = (object) $X;',
        'Code' => 'if (is_string($X)) { $X = new Javascript($X); }',
        'Query' => 'if (is_array($X)) { $X = QueryObject::create($X); }',
        'Pair' => 'if (is_countable($X) && count($X) !== 2) { throw new InvalidArgumentException(sprintf(\'Expected exactly %d items for $X, got %d.\', 2, count($X))); }',
        '=' => '$this->X = $X;',
    ];
    $checks = [];
    $object = false;
    while ($body !== '') {
        foreach ($patterns as $name => $pattern) {
            $regex = '/^' . preg_replace('/\\\\\$X\b|(?<=>)X/', '(?:\\\\$)?(\w+)', preg_quote($pattern, '/')) . '\s*/';
            if (preg_match($regex, $body, $match)) {
                if (count(array_unique(array_slice($match, 1))) !== 1) {
                    throw new LogicException('Mixed variables in ' . $class);
                }
                $checks[$match[1]] ??= [];
                if ($name !== '=' && $name !== '') {
                    $checks[$match[1]][] = $name;
                }
                $body = substr($body, strlen($match[0]));
                continue 2;
            }
        }
        throw new LogicException(sprintf('Unknown statement in %s: %s', $class, $body));
    }

    return $checks;
}

/** The types' short names, which must stay unambiguous. */
$short = [];
function types(ReflectionParameter $parameter, array &$short): string
{
    return implode('|', array_map(static function (string $type) use (&$short): string {
        $position = strrpos($type, '\\');
        $name = $position === false ? $type : substr($type, $position + 1);
        if (($short[$name] ??= $type) !== $type) {
            throw new LogicException(sprintf('Two types named %s', $name));
        }

        return $name;
    }, explode('|', preg_replace('/^\?(.*)$/', '$1|null', (string) $parameter->getType()))));
}

function doc(string|false $comment, string $indent): string
{
    $lines = array_map(static fn (string $line): string => trim(preg_replace('#^\s*(/\*\*|\*/|\*)#', '', $line)), explode("\n", (string) $comment));
    $text = [];
    $links = [];
    foreach ($lines as $line) {
        if (str_starts_with($line, '@see ')) {
            $links[] = '<' . substr($line, 5) . '>';
        } elseif (str_starts_with($line, '@') || ($line === '' && $text !== [])) {
            if ($links !== [] || str_starts_with($line, '@')) {
                break;
            }
        } elseif ($line !== '' && ! str_starts_with($line, '- ') && ! str_ends_with($line, ':')) {
            $text[] = $line;
        }
    }
    $result = '';
    foreach (explode("\n", wordwrap(strtr(implode(' ', $text), ['[' => '\\[', ']' => '\\]', '<' => '\\<', '>' => '\\>']), 76 - strlen($indent))) as $line) {
        $result .= rtrim($indent . '/// ' . $line) . "\n";
    }
    foreach ($links as $link) {
        $result .= $indent . "///\n" . $indent . '/// ' . $link . "\n";
    }

    return $result;
}

foreach (FAMILIES as $family) {
    $factory = 'MongoDB\\Builder\\' . $family;
    $trait = new ReflectionClass($factory . '\\FactoryTrait');
    $paths = ["src/Builder/$family/FactoryTrait.php"];
    if ($family === 'Stage') {
        $paths[] = 'src/Builder/Stage/FluentFactoryTrait.php';
    }
    $entries = '';
    $fluent = '';
    $seen = [];
    foreach ($trait->getMethods() as $method) {
        // The factory class can override the trait's method.
        $class = (string) $method->getReturnType();
        if ($method->getName() === 'unset' && $family === 'Update') {
            $class = 'MongoDB\\Builder\\Update\\UnsetOperator';
        }
        $reflection = new ReflectionClass($class);
        $seen[] = $class;
        $path = 'src/' . strtr(substr($class, 8), '\\', '/') . '.php';
        $paths[] = $path;
        $checks = checks(file_get_contents($root . '/' . $path), $class);
        $constants = $reflection->getConstants();
        $interfaces = array_diff(class_implements($class), ...array_map(class_implements(...), array_values(class_implements($class))));
        $parameters = '';
        $names = [];
        foreach ($reflection->getConstructor()->getParameters() as $parameter) {
            $name = $parameter->getName();
            $list = $checks[$name];
            if ($parameter->isOptional() && ! $parameter->isVariadic()) {
                if (! $parameter->isDefaultValueAvailable()) {
                    throw new LogicException('Default of ' . $class);
                }
                array_unshift($list, match ($parameter->getDefaultValue()) {
                    MongoDB\Builder\Type\Optional::Undefined => 'Optional',
                    [] => 'DefaultEmpty',
                    'js' => 'DefaultJs',
                    true => 'DefaultTrue',
                });
            }
            $names[] = $name;
            $parameters .= sprintf(
                "        %s: %s \"%s\" \"%s\" [%s],\n",
                snake($name),
                $parameter->isVariadic() ? 'Arguments' : 'Argument',
                $name,
                types($parameter, $short),
                implode(', ', $list),
            );
        }
        if (array_keys($constants['PROPERTIES']) != $names && array_diff(array_keys($constants['PROPERTIES']), $names)) {
            throw new LogicException('Properties of ' . $class);
        }
        $properties = [];
        foreach ($constants['PROPERTIES'] as $property => $name) {
            $properties[] = sprintf('"%s" => %s', $property, $name === null ? 'None' : 'Some("' . $name . '")');
        }
        // The methods that the factory class replaces, by hand in
        // crates/mongodb/src/builder/<family>.rs.
        $replaced = in_array([$family, $method->getName()], [['Query', 'regex'], ['Stage', 'match'], ['Stage', 'out'], ['Update', 'unset']], true);
        if ($family === 'Stage' && ! $replaced) {
            $fluent .= sprintf(
                "\n%s    %s(%s);\n",
                doc($method->getDocComment(), '    '),
                snake($method->getName()),
                implode(', ', array_map(
                    static fn (ReflectionParameter $parameter): string => snake($parameter->getName()) . ': ' . ($parameter->isVariadic() ? 'Arguments' : 'Argument'),
                    $reflection->getConstructor()->getParameters(),
                )),
            );
        }
        $entries .= "\n" . doc($method->getDocComment(), '    ');
        $entries .= sprintf(
            "    %s \"%s\" = \"%s\" [%s] %s %s {%s} (%s);\n",
            $replaced ? 'generated_' . str_replace('r#', '', snake($method->getName())) : snake($method->getName()),
            $method->getName(),
            $reflection->getShortName(),
            implode(', ', array_map(static fn (string $name): string => '"' . substr($name, strrpos($name, '\\') + 1) . '"', array_values($interfaces))),
            $constants['ENCODE']->name,
            $constants['NAME'] === null ? '(None)' : '(Some("' . $constants['NAME'] . '"))',
            implode(', ', $properties),
            $parameters === '' ? '' : "\n" . $parameters . '    ',
        );
    }
    foreach (glob("$root/src/Builder/$family/*{Operator,Stage,Accumulator}.php", GLOB_BRACE) as $file) {
        if (! in_array($factory . '\\' . basename($file, '.php'), $seen, true)) {
            throw new LogicException('No factory method for ' . $file);
        }
    }
    $header = "//! The operators of `$factory`, generated by `oracle/builder.php`.\n//!\n";
    foreach ($paths as $path) {
        $header .= "//! Upstream: mongodb/mongodb $path\n";
    }
    file_put_contents(
        $output . '/' . strtolower($family) . '.rs',
        $header . "\nuse crate::builder::operator::" . ($fluent === '' ? 'operators' : '{fluent, operators}') . ";\n\noperators! {\n    \"" . addslashes($factory) . "\";\n" . $entries . "}\n"
            . ($fluent === '' ? '' : "\nfluent! {" . substr($fluent, 0) . "}\n"),
    );
    fprintf(STDERR, "%s: %d operators\n", $family, count($seen));
}
ksort($short);
foreach ($short as $name => $type) {
    echo $name, "\t", $type, "\n";
}
