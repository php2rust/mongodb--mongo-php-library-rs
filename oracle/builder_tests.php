<?php

/**
 * Translates upstream's generated tests of the aggregation builder
 * (tests/Builder/{Accumulator,Expression,Query,Search,Stage,Update}) to Rust:
 *
 *     php oracle/builder_tests.php <php-parser autoload.php> \
 *         <upstream/mongodb/mongodb> crates/mongodb/tests
 *
 * Writes tests/builder/<family>/<class>.rs, tests/builder/<family>/mod.rs and
 * tests/data/builder/<family>.json (the expected pipelines). A test class
 * with code that is not translated is named on stderr: port it by hand.
 * Needs ext-mongodb and nikic/php-parser 5.
 */

declare(strict_types=1);

use PhpParser\Node;
use PhpParser\Node\Expr;
use PhpParser\Node\Scalar;

error_reporting(E_ALL & ~E_DEPRECATED);
set_error_handler(static function (int $severity, string $message, string $file, int $line): bool {
    if (! (error_reporting() & $severity)) {
        return true;
    }
    throw new ErrorException($message, 0, $severity, $file, $line);
});

[, $autoload, $root, $output] = $argv;
require $autoload;
spl_autoload_register(static function (string $class) use ($root): void {
    foreach (['MongoDB\\Tests\\' => '/tests/', 'MongoDB\\' => '/src/'] as $prefix => $directory) {
        $file = $root . $directory . strtr(substr($class, strlen($prefix)), '\\', '/') . '.php';
        if (str_starts_with($class, $prefix) && is_file($file)) {
            require $file;

            return;
        }
    }
});

const KEYWORDS = ['match', 'mod', 'type', 'in', 'if', 'else', 'let', 'as', 'where', 'move', 'ref', 'loop', 'use', 'box'];
const MODULES = ['Accumulator', 'Expression', 'Query', 'Search', 'Stage', 'Update', 'Variable'];

class Untranslated extends Exception
{
}

function snake(string $name): string
{
    $name = strtolower(preg_replace('/(?<=[a-z0-9])(?=[A-Z])/', '_', $name));

    return in_array($name, KEYWORDS, true) ? 'r#' . $name : $name;
}

function text(string $value): string
{
    if (substr_count($value, "\n") > 1 || substr_count($value, '"') > 1) {
        $hash = str_contains($value, '"') ? '#' : '';

        return 'r' . $hash . '"' . $value . '"' . $hash;
    }

    return '"' . strtr($value, ['\\' => '\\\\', '"' => '\\"', "\n" => '\\n', "\t" => '\\t', "\r" => '\\r']) . '"';
}

/** Breaks the lists in brackets that are too long for one line. */
function layout(string $code, int $level): string
{
    if (strlen($code) + 4 * $level <= 90) {
        return $code;
    }
    // Strings hold brackets and commas too: cut the code into tokens first.
    preg_match_all('/r#".*?"#|r"[^"]*"|"(?:[^"\\\\]|\\\\.)*"|[\[({]|[\])}]|, |[^"\[\](){},r]+|./s', $code, $match);
    $result = '';
    $depth = 0;
    $items = [''];
    foreach ($match[0] as $token) {
        if ($token === '(' || $token === '[' || $token === '{') {
            if ($depth++ === 0) {
                $result .= $token;
                $items = [''];
                continue;
            }
        } elseif ($token === ')' || $token === ']' || $token === '}') {
            if (--$depth === 0) {
                $indent = "\n" . str_repeat('    ', $level);
                $single = count($items) === 1 && preg_match('/^&?[a-z_:#]+!?[\[(]/', $items[0]);
                if ($items === ['']) {
                    $result .= $token;
                } elseif ($single) {
                    // One nested list: its brackets stay on this line.
                    $result .= layout($items[0], $level) . $token;
                } else {
                    foreach ($items as $item) {
                        $result .= $indent . '    ' . layout($item, $level + 1) . ',';
                    }
                    $result .= $indent . $token;
                }
                continue;
            }
        } elseif ($token === ', ' && $depth === 1) {
            $items[] = '';
            continue;
        }
        if ($depth === 0) {
            $result .= $token;
        } else {
            $items[count($items) - 1] .= $token;
        }
    }

    return $result;
}

final class Translator
{
    /** @var array<string, true> the names that the Rust file imports */
    public array $uses = [];

    /** @var array<string, true> the helpers of tests/builder/support.rs */
    public array $helpers = [];

    /** @var array<string, Expr\StaticCall> the variables that hold a first class callable */
    private array $callables = [];

    private function builder(string $name): string
    {
        $this->uses[$name] = true;

        return $name;
    }

    private function helper(string $name): string
    {
        $this->helpers[$name] = true;

        return $name;
    }

    /** @param list<array{?string, string}> $items */
    private function array(array $items): string
    {
        if ($items === []) {
            return 'php_array![]';
        }
        $keyed = array_filter($items, static fn (array $item): bool => $item[0] !== null) !== [];
        $index = 0;
        $result = [];
        foreach ($items as [$key, $value]) {
            $result[] = $keyed ? ($key ?? (string) $index++) . ' => ' . $value : $value;
        }

        return 'php_array![' . implode(', ', $result) . ']';
    }

    /** @return list<array{?string, string}> */
    private function items(Expr\Array_ $array): array
    {
        $items = [];
        foreach ($array->items as $item) {
            if ($item->unpack || $item->byRef) {
                throw new Untranslated('spread in an array');
            }
            $items[] = [$item->key === null ? null : $this->expression($item->key), $this->expression($item->value)];
        }

        return $items;
    }

    /**
     * @param list<Node\Arg> $arguments
     *
     * @return list<array{?string, string}>
     */
    private function variadic(array $arguments): array
    {
        $items = [];
        foreach ($arguments as $argument) {
            if ($argument instanceof Node\VariadicPlaceholder) {
                throw new Untranslated('a first class callable');
            }
            if ($argument->unpack) {
                if (! $argument->value instanceof Expr\Array_) {
                    throw new Untranslated('spread of an expression');
                }
                array_push($items, ...$this->items($argument->value));
            } else {
                $items[] = [$argument->name === null ? null : text($argument->name->name), $this->expression($argument->value)];
            }
        }

        return $items;
    }

    /** @param list<Node\Arg> $arguments */
    private function parameters(ReflectionFunctionAbstract $function, array $arguments): string
    {
        $positional = [];
        $named = [];
        foreach ($arguments as $argument) {
            if ($argument instanceof Node\VariadicPlaceholder) {
                throw new Untranslated('a first class callable');
            }
            if ($argument->name !== null) {
                $named[$argument->name->name] = $argument;
            } else {
                $positional[] = $argument;
            }
        }
        $result = [];
        foreach ($function->getParameters() as $parameter) {
            $name = $parameter->getName();
            if ($parameter->isVariadic()) {
                $result[] = $this->array($this->variadic([...$positional, ...array_values($named)]));
                $positional = $named = [];
                continue;
            }
            $argument = array_shift($positional) ?? $named[$name] ?? null;
            unset($named[$name]);
            if ($argument !== null && $function->getName() === 'regex' && $name === 'flags') {
                $result[] = 'Some(' . $this->expression($argument->value) . ')';
                continue;
            }
            if ($argument !== null) {
                if ($argument->unpack) {
                    throw new Untranslated('spread for a fixed parameter');
                }
                $result[] = $this->expression($argument->value);
                continue;
            }
            $default = $parameter->getDefaultValue();
            $result[] = match (true) {
                $default === MongoDB\Builder\Type\Optional::Undefined => $this->builder('Optional') . '::Undefined',
                $default === null => 'None',
                default => $this->value($default),
            };
        }
        if ($positional !== [] || $named !== []) {
            throw new Untranslated('too many arguments');
        }

        return implode(', ', $result);
    }

    private function value(mixed $value): string
    {
        return match (true) {
            $value === [] => 'php_array![]',
            is_bool($value), is_int($value) => var_export($value, true),
            is_float($value) => var_export($value, true),
            is_string($value) => text($value),
        };
    }

    private function name(Node $node): string
    {
        if (! $node instanceof Node\Name) {
            throw new Untranslated('a class expression');
        }

        return $node->toString();
    }

    private function short(string $class): string
    {
        return substr($class, (int) strrpos('\\' . $class, '\\'));
    }

    /** The value of a constant date expression. */
    private function date(Expr $node): DateTimeInterface
    {
        if (
            ! $node instanceof Expr\New_ || ! in_array($this->name($node->class), ['DateTime', 'DateTimeImmutable'], true)
            || count($node->args) !== 2 || ! $node->args[0]->value instanceof Scalar\String_
        ) {
            throw new Untranslated('a date');
        }

        return new DateTimeImmutable($node->args[0]->value->value, new DateTimeZone('UTC'));
    }

    public function expression(Expr $node): string
    {
        if ($node instanceof Scalar\String_) {
            return text($node->value);
        }
        if ($node instanceof Scalar\Int_ || $node instanceof Scalar\Float_) {
            return var_export($node->value, true);
        }
        if ($node instanceof Expr\UnaryMinus) {
            return '-' . $this->expression($node->expr);
        }
        if ($node instanceof Expr\ConstFetch) {
            $name = strtolower($node->name->toString());

            return $name === 'null' ? 'Value::Null' : $name;
        }
        if ($node instanceof Expr\Array_) {
            return $this->array($this->items($node));
        }
        if ($node instanceof Expr\Cast\Object_ && $node->expr instanceof Expr\Array_) {
            return $this->helper('object') . '(' . $this->expression($node->expr) . ')';
        }
        if ($node instanceof Expr\Variable && is_string($node->name)) {
            return snake($node->name) . '.clone()';
        }
        if ($node instanceof Expr\ClassConstFetch) {
            $class = $this->short($this->name($node->class));
            if (in_array($class, ['Sort', 'TimeUnit'], true)) {
                return $this->builder($class) . '::' . $node->name->name;
            }
            throw new Untranslated('constant of ' . $class);
        }
        if ($node instanceof Expr\BinaryOp\Mul) {
            return $this->expression($node->left) . ' * ' . $this->expression($node->right);
        }
        if ($node instanceof Expr\FuncCall && $node->name instanceof Expr\Variable) {
            $callable = $this->callables[$node->name->name] ?? throw new Untranslated('a callable');

            return $this->expression(new Expr\StaticCall($callable->class, $callable->name, $node->args));
        }
        if ($node instanceof Expr\MethodCall) {
            return $this->fluent($node);
        }
        if ($node instanceof Expr\FuncCall && $this->short($this->name($node->name)) === 'object') {
            return $this->helper('object') . '(' . $this->array($this->variadic($node->args)) . ')';
        }
        if ($node instanceof Expr\StaticCall) {
            $class = $this->name($node->class);
            $short = $this->short($class);
            if ($class === 'MongoDB\BSON\Document' && $node->name->name === 'fromPHP') {
                return $this->helper('document') . '(&' . $this->expression($node->args[0]->value) . ')';
            }
            if (! in_array($short, MODULES, true)) {
                throw new Untranslated('call of ' . $class);
            }
            // PHP finds a method in any letter case; reflection gives its name.
            $function = new ReflectionMethod($class, $node->name->name);
            $method = $function->getName();
            $call = $this->builder(strtolower($short)) . '::' . snake($method)
                . '(' . $this->parameters($function, $node->args) . ')';

            return $short === 'Variable' && $method !== 'variable' ? $call : $call . '?';
        }
        if ($node instanceof Expr\New_) {
            $class = $this->short($this->name($node->class));
            $first = ($node->args[0] ?? null)?->value;
            switch ($class) {
                case 'Pipeline':
                case 'UpdatePipeline':
                    return $this->builder($class) . '::new(&' . $this->array($this->variadic($node->args)) . ')?';
                case 'Update':
                    return $this->builder($class) . '::new(' . $this->array($this->variadic($node->args)) . ')?';
                case 'stdClass':
                    return $this->helper('object') . '(php_array![])';
                case 'UTCDateTime':
                    $milliseconds = $first instanceof Scalar\Int_ ? $first->value : (int) (string) new MongoDB\BSON\UTCDateTime($this->date($first));

                    return $this->helper('utc_date_time') . '(' . $milliseconds . ')';
                case 'DateTimeImmutable':
                    return $this->helper('date_time') . '(' . $this->date($node)->getTimestamp() . ')';
                case 'ObjectId':
                case 'Decimal128':
                case 'BSONArray':
                    return $this->helper(['ObjectId' => 'object_id', 'BSONArray' => 'bson_array'][$class] ?? strtolower($class))
                        . '(' . implode(', ', array_map(fn (Node\Arg $argument): string => $this->expression($argument->value), $node->args)) . ')';
                case 'Regex':
                    $flags = ($node->args[1] ?? null)?->value ?? new Scalar\String_('');

                    return $this->helper('regex') . '(' . $this->expression($first) . ', ' . $this->expression($flags) . ')';
                case 'Int64':
                    return $this->helper('int64') . '(' . $first->value . ')';
                case 'Binary':
                    if (! $first instanceof Expr\FuncCall) {
                        throw new Untranslated('Binary');
                    }
                    $function = $this->name($first->name);
                    $bytes = $function($first->args[0]->value->value);

                    return $this->helper('binary') . '(&[' . implode(', ', array_map(static fn (string $byte): string => sprintf('0x%02x', ord($byte)), str_split($bytes))) . '], '
                        . (isset($node->args[1]) ? constant('MongoDB\\BSON\\Binary::' . $node->args[1]->value->name->name) : 0) . ')';
            }
            throw new Untranslated('new ' . $class);
        }
        throw new Untranslated($node->getType());
    }

    /** A chain of calls on `$factory`, a class with FluentFactoryTrait. */
    private function fluent(Expr\MethodCall $node): string
    {
        $method = $node->name->name;
        if ($node->var instanceof Expr\Variable && $node->var->name === 'factory') {
            $object = $this->builder('FluentPipelineFactory') . '::new()';
        } elseif ($node->var instanceof Expr\MethodCall) {
            $object = $this->fluent($node->var);
        } else {
            throw new Untranslated('call of ' . $method);
        }
        if ($method === 'getPipeline') {
            return $object . '.pipeline()?';
        }
        $function = new ReflectionMethod('MongoDB\Builder\Stage\FluentFactoryTrait', $method);

        return $object . '.' . snake($method) . '(' . $this->parameters($function, $node->args) . ')?';
    }

    public function statement(Node\Stmt $node, string $family): string
    {
        if (! $node instanceof Node\Stmt\Expression) {
            throw new Untranslated($node->getType());
        }
        $expression = $node->expr;
        if ($expression instanceof Expr\Assign && $expression->var instanceof Expr\Variable) {
            $name = $expression->var->name;
            $value = $expression->expr;
            if ($value instanceof Expr\StaticCall && $value->isFirstClassCallable()) {
                $this->callables[$name] = $value;

                return '';
            }
            if ($value instanceof Expr\New_ && $value->class instanceof Node\Stmt\Class_ && $name === 'factory') {
                return '';
            }

            return '    let ' . snake($name) . ' = ' . layout($this->expression($value), 1) . ";\n";
        }
        if (
            ($expression instanceof Expr\MethodCall || $expression instanceof Expr\StaticCall)
            && in_array($name = $expression->name->name, ['assertSamePipeline', 'assertSameUpdate'], true)
        ) {
            [$expected, $actual] = $expression->args;
            if (! $expected->value instanceof Expr\ClassConstFetch || $this->short($this->name($expected->value->class)) !== 'Pipelines') {
                throw new Untranslated('the expected value');
            }
            $actual = $actual->value instanceof Expr\Variable ? '&' . snake($actual->value->name) : '&' . layout($this->expression($actual->value), 1);

            return sprintf("    %s(\"%s\", \"%s\", %s)\n", $this->helper(snake($name)), strtolower($family), $expected->value->name->name, $actual);
        }
        throw new Untranslated('statement ' . $expression->getType());
    }
}

$parser = (new PhpParser\ParserFactory())->createForHostVersion();
$finder = new PhpParser\NodeFinder();
foreach (['Accumulator', 'Expression', 'Query', 'Search', 'Stage', 'Update'] as $family) {
    $directory = $output . '/builder/' . strtolower($family);
    @mkdir($directory, 0777, true);
    @mkdir($output . '/data/builder', 0777, true);
    $modules = [];
    foreach (glob("$root/tests/Builder/$family/*Test.php") as $file) {
        $traverser = new PhpParser\NodeTraverser(new PhpParser\NodeVisitor\NameResolver());
        $nodes = $traverser->traverse($parser->parse(file_get_contents($file)));
        $module = snake(basename($file, '.php'));
        $translator = new Translator();
        $functions = '';
        try {
            foreach ($finder->findInstanceOf($nodes, Node\Stmt\ClassMethod::class) as $method) {
                $body = '';
                foreach ($method->stmts as $statement) {
                    $body .= $translator->statement($statement, $family);
                }
                if ($method->params !== []) {
                    throw new Untranslated('a data provider');
                }
                $functions .= "\n#[test]\nfn " . $method->name->name . "() -> Result<(), Thrown> {\n" . $body . "}\n";
            }
        } catch (Untranslated $exception) {
            fprintf(STDERR, "%s: %s\n", substr($file, strlen($root) + 1), $exception->getMessage());
            // A test that somebody ported by hand is still a module.
            if (is_file("$directory/$module.rs")) {
                $modules[] = $module;
            }
            continue;
        }
        $modules[] = $module;
        ksort($translator->uses);
        ksort($translator->helpers);
        $rust = '//! Upstream: mongodb/mongodb ' . substr($file, strlen($root) + 1) . "\n\n";
        if (str_contains($functions, 'php_array!')) {
            $rust .= "use php2rs_compatibility_tools::php_array;\n";
        }
        $rust .= 'use php2rs_compatibility_tools::value::' . (str_contains($functions, 'Value::') ? '{Thrown, Value}' : 'Thrown') . ";\n";
        if ($translator->uses !== []) {
            $rust .= 'use php2rs_mongodb_mongodb::builder::{' . implode(', ', array_keys($translator->uses)) . "};\n";
        }
        $rust .= "\nuse crate::builder::support::{" . implode(', ', array_keys($translator->helpers)) . "};\n" . $functions;
        file_put_contents("$directory/$module.rs", $rust);
    }
    sort($modules);
    file_put_contents("$directory/mod.rs", "//! The tests of `MongoDB\\Builder\\$family`.\n//!\n//! Upstream: none\n\n" . implode('', array_map(static fn (string $module): string => "mod $module;\n", $modules)));
    $expected = [];
    foreach ((new ReflectionEnum("MongoDB\\Tests\\Builder\\$family\\Pipelines"))->getCases() as $case) {
        $expected[$case->getName()] = json_decode($case->getBackingValue(), false, 512, JSON_THROW_ON_ERROR);
    }
    $lines = [];
    foreach ($expected as $name => $pipeline) {
        $lines[] = json_encode($name) . ': ' . json_encode($pipeline, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION);
    }
    file_put_contents($output . '/data/builder/' . strtolower($family) . '.json', "{\n" . implode(",\n", $lines) . "\n}\n");
}
