<?php

/**
 * Records `MongoDB\BSON\Binary::fromVector()` and the reading of vector data.
 *
 *     php oracle/recorders/binary_vector.php > crates/ext-mongodb/tests/data/binary_vector.tsv
 *
 * A line has the vector type, the elements as JSON (or `-` and the data as
 * hexadecimal digits), and the result: `=` data, vector type and elements, or
 * `!` and the exception.
 */

use MongoDB\BSON\Binary;
use MongoDB\BSON\VectorType;

function shown(callable $make): string
{
    try {
        $binary = $make();

        return '=' . bin2hex($binary->getData()) . ' ' . $binary->getVectorType()->name . ' '
            . json_encode($binary->toArray(), JSON_PRESERVE_ZERO_FRACTION);
    } catch (Throwable $e) {
        return '!' . $e::class . ': ' . $e->getMessage();
    }
}

mt_srand(20261226);
$vectors = [
    '[]', '[1,2,-3]', '[1.5,-2.25]', '[true,false,true]', '[0,1,1,0,1,0,0,1,1]', '["a"]', '[127,-128]', '[128]',
    '[-129]', '[2]', '[null]', '[[1]]', '{"a":1}', '{"1":1,"0":2}', '[0.1]', '[1,2.5]', '[true,2]', '[1.0,true]',
];
for ($i = 0; $i < 40; $i++) {
    $elements = [];
    for ($j = mt_rand(0, 20); $j > 0; $j--) {
        $elements[] = match ($i % 4) {
            0 => mt_rand(-140, 140),
            1 => mt_rand(-1000000, 1000000) / 64,
            2 => mt_rand(0, 1),
            3 => (bool) mt_rand(0, 1),
        };
    }

    $vectors[] = json_encode($elements, JSON_PRESERVE_ZERO_FRACTION);
}

foreach (VectorType::cases() as $type) {
    foreach ($vectors as $json) {
        $result = shown(static fn () => Binary::fromVector(json_decode($json, true), $type));
        echo $type->name, "\t", $json, "\t", $result, "\n";
    }
}

$data = [
    '', '03', '0300', '030001ff', '030101', '1000', '1001', '1003ff', '1003f8', '1008ff', '100700', '100780',
    '27000000803f', '27010000803f', '270001', '5500',
];
foreach ($data as $hex) {
    echo "-\t", $hex, "\t", shown(static fn () => new Binary(hex2bin($hex), Binary::TYPE_VECTOR)), "\n";
}
