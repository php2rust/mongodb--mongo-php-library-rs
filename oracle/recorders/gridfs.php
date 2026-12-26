<?php

/**
 * Random operations on a GridFS bucket, on its streams and on the names of
 * its stream wrapper, with their results, for
 * crates/mongodb/tests/gridfs/recorded_test.rs.
 *
 *     php oracle/recorders/gridfs.php [cases] [seed]
 *
 * An operation is a list with its name and its arguments. A result is the
 * canonical extended JSON of `{v: <value>}`, or the class and the message of
 * what was thrown, and the messages of the PHP errors. Upload dates are left
 * out, and "DB" is the name of the database.
 */

declare(strict_types=1);

use MongoDB\BSON\Document;
use MongoDB\Client;
use MongoDB\GridFS\Bucket;

$root = is_dir('/oracle/vendor/mongodb/mongodb') ? '/oracle/vendor/mongodb/mongodb' : dirname(__DIR__, 2) . '/upstream/mongodb/mongodb';
spl_autoload_register(static function (string $class) use ($root): void {
    if (str_starts_with($class, 'MongoDB\\') && is_file($file = $root . '/src/' . strtr(substr($class, 8), '\\', '/') . '.php')) {
        require $file;
    }
});
require_once $root . '/src/functions.php';

define('DATABASE', 'php2rust_gridfs_recorder_' . getmypid() . '_' . mt_rand());
const ARRAYS = ['root' => 'array', 'document' => 'array', 'array' => 'array'];

const STREAM_OPERATIONS = ['read', 'write', 'seek', 'tell', 'eof', 'stat', 'close', 'contents', 'document', 'id'];

$count = (int) ($argv[1] ?? 60);
mt_srand((int) ($argv[2] ?? 1));

$errors = [];
set_error_handler(static function (int $level, string $message) use (&$errors): bool {
    $errors[] = $message;

    return true;
});

function pick(array $values): mixed
{
    return $values[mt_rand(0, count($values) - 1)];
}

function chance(int $percent): bool
{
    return mt_rand(1, 100) <= $percent;
}

function text(int $max): string
{
    return substr(str_repeat('abcdefghijklmnopqrstuvwxyz', 4), mt_rand(0, 25), mt_rand(0, $max));
}

function id(): mixed
{
    return pick([1, 1, 1, 1, 2, 2, 2, 'x', 'x', 'x', 'a b/ü?', null, 1.5, true, ['a' => 1], ['a' => ['b' => []]], [1, 'z'], ['$gt' => 0], ['$oid' => '5f0000000000000000000001']]);
}

function name(): string
{
    return pick(['f', 'f', 'f', 'f', 'f', 'f', 'g', 'g', 'g', 'dir/h.txt', '', 'q?x=%20#1', 'ünï']);
}

function path(): string
{
    return 'gridfs://' . (chance(90) ? 'alias' : pick(['other', '', 'alias2'])) . (chance(95) ? '/' . name() : '');
}

function options(): object
{
    $options = ['_id' => id()];
    if (chance(80)) {
        $options['chunkSizeBytes'] = pick([1, 2, 3, 4, 5, 7, 16, 100]);
    }
    if (chance(5)) {
        $options['chunkSizeBytes'] = pick([0, -1, '3', null]);
    }
    if (chance(20)) {
        $options['metadata'] = pick([['m' => 1], ['m' => ['n' => [1]]], (object) [], null, 5]);
    }
    if (chance(5)) {
        unset($options['_id']);
        $options['_id'] = 7;
        $options['unknown'] = 1;
    }

    return (object) $options;
}

function context(): object
{
    $context = [];
    if (chance(30)) {
        $context['revision'] = mt_rand(-3, 3);
    }
    if (chance(20)) {
        $context['chunkSizeBytes'] = pick([1, 2, 5]);
    }
    if (chance(5)) {
        $context['collectionWrapper'] = pick([null, 1, 'x', []]);
    }

    return (object) $context;
}

function mode(): string
{
    return chance(90) ? pick(['r', 'rb', 'w', 'wb']) : pick(['a', 'r+', 'w+', 'x', 'c', 'rt', 'wt']);
}

/** An operation on a stream. */
function stream_operation(int $handle): array
{
    return match (mt_rand(0, 13)) {
        0, 1, 2 => ['read', $handle, mt_rand(1, 12)],
        3, 4 => ['write', $handle, text(12)],
        5, 6, 7 => ['seek', $handle, mt_rand(-12, 20), mt_rand(0, 2)],
        8 => ['tell', $handle],
        9 => ['eof', $handle],
        10 => ['stat', $handle],
        11 => ['contents', $handle, pick([null, 1, 5, 0]), pick([-1, -1, 0, 3])],
        12 => ['document', $handle],
        13 => ['id', $handle],
    };
}

function open_operation(int $handle): array
{
    return match (mt_rand(0, 4)) {
        0 => ['open_upload', $handle, name(), options()],
        1 => ['open_download', $handle, id()],
        2 => ['open_download_by_name', $handle, name(), mt_rand(-3, 3)],
        3, 4 => ['fopen', $handle, path(), mode(), context()],
    };
}

function bucket_operation(): array
{
    return match (mt_rand(0, 13)) {
        0, 1 => ['upload', name(), text(20), options()],
        2 => ['download', id()],
        3 => ['download_by_name', name(), mt_rand(-3, 3)],
        4 => chance(50) ? ['delete', id()] : ['delete_by_name', name()],
        5 => chance(50) ? ['rename', id(), name()] : ['rename_by_name', name(), name()],
        6, 7 => ['put', path(), text(20)],
        8 => ['get', path()],
        9 => [pick(['file_exists', 'is_file', 'is_dir', 'filesize', 'filetype']), path()],
        10 => ['file_rename', path(), path()],
        11 => ['unlink', path()],
        12 => ['copy', path(), path()],
        13 => ['corrupt', pick([
            ['chunks', ['n' => mt_rand(0, 2)], null],
            ['chunks', ['n' => 1], ['n' => 0]],
            ['chunks', ['n' => 1], ['n' => 5]],
            ['chunks', ['n' => 0], ['data' => ['$binary' => ['base64' => 'YWI=', 'subType' => '00']]]],
            ['chunks', ['n' => 0], ['data' => 'ab']],
            ['files', [], ['length' => pick([0, 3, -1, 'x', 4.0, null, ['$numberLong' => '30']])]],
            ['files', [], ['chunkSize' => pick([0, 1, 3, 'x', 4.0])]],
        ])],
    };
}

/** @return list<array> */
function operations(): array
{
    $operations = [];
    for ($i = mt_rand(1, 3); $i > 0; $i--) {
        $operations[] = ['upload', name(), text(20), options()];
    }

    for ($i = mt_rand(3, 10); $i > 0; $i--) {
        if (chance(50)) {
            $operations[] = bucket_operation();
            continue;
        }

        // What a stream throws when it goes away without fclose() is lost in
        // the port, so each stream is closed.
        $handle = mt_rand(0, 1);
        $operations[] = ['close', $handle];
        $operations[] = open_operation($handle);
        for ($j = mt_rand(1, 6); $j > 0; $j--) {
            $operations[] = chance(85) ? stream_operation(chance(85) ? $handle : 1 - $handle) : bucket_operation();
        }
    }

    return [...$operations, ['close', 0], ['close', 1]];
}

/** The PHP value of the extended JSON of an argument. */
function argument(mixed $json): mixed
{
    return Document::fromJSON(json_encode(['v' => $json]))->toPHP(ARRAYS)['v'];
}

function undated(mixed $file): mixed
{
    $file = (array) $file;
    if (isset($file['uploadDate'])) {
        $file['uploadDate'] = 'set';
    }

    return $file;
}

$client = new Client(getenv('MONGODB_URI'));
$database = $client->getDatabase(DATABASE);

function run(Bucket $bucket, array &$handles, array $operation): mixed
{
    $name = array_shift($operation);
    $a = $operation;
    if (in_array($name, STREAM_OPERATIONS, true)) {
        $stream = $handles[$a[0]];
    }

    switch ($name) {
        case 'open_upload':
            $handles[$a[0]] = $bucket->openUploadStream($a[1], argument($a[2]));

            return 'open';
        case 'open_download':
            $handles[$a[0]] = $bucket->openDownloadStream(argument($a[1]));

            return 'open';
        case 'open_download_by_name':
            $handles[$a[0]] = $bucket->openDownloadStreamByName($a[1], ['revision' => $a[2]]);

            return 'open';
        case 'fopen':
            $stream = fopen($a[1], $a[2], false, stream_context_create(['gridfs' => argument($a[3])]));
            if ($stream === false) {
                return false;
            }

            $handles[$a[0]] = $stream;

            return 'open';
        case 'read':
            return fread($stream, $a[1]);
        case 'write':
            return fwrite($stream, $a[1]);
        case 'seek':
            return fseek($stream, $a[1], $a[2]);
        case 'tell':
            return ftell($stream);
        case 'eof':
            return feof($stream);
        case 'stat':
            $stat = fstat($stream);
            if ($stat !== false) {
                foreach ([9, 10, 'mtime', 'ctime'] as $key) {
                    $stat[$key] = $stat[$key] > 0;
                }
            }

            return $stat;
        case 'close':
            unset($handles[$a[0]]);

            return fclose($stream);
        case 'contents':
            return stream_get_contents($stream, $a[1], $a[2]);
        case 'document':
            return undated($bucket->getFileDocumentForStream($stream));
        case 'id':
            return $bucket->getFileIdForStream($stream);
        case 'upload':
            $source = fopen('php://temp', 'w+b');
            fwrite($source, $a[1]);
            rewind($source);

            return $bucket->uploadFromStream($a[0], $source, argument($a[2]));
        case 'download':
        case 'download_by_name':
            $destination = fopen('php://temp', 'w+b');
            if ($name === 'download') {
                $bucket->downloadToStream(argument($a[0]), $destination);
            } else {
                $bucket->downloadToStreamByName($a[0], $destination, ['revision' => $a[1]]);
            }

            return stream_get_contents($destination, null, 0);
        case 'delete':
            $bucket->delete(argument($a[0]));

            return null;
        case 'delete_by_name':
            $bucket->deleteByName($a[0]);

            return null;
        case 'rename':
            $bucket->rename(argument($a[0]), $a[1]);

            return null;
        case 'rename_by_name':
            $bucket->renameByName($a[0], $a[1]);

            return null;
        case 'put':
            return file_put_contents($a[0], $a[1]);
        case 'get':
            return file_get_contents($a[0]);
        case 'file_rename':
            return rename($a[0], $a[1]);
        case 'unlink':
            return unlink($a[0]);
        case 'copy':
            return copy($a[0], $a[1]);
        case 'corrupt':
            [$collection, $filter, $change] = $a[0];
            $collection = $collection === 'files' ? $bucket->getFilesCollection() : $bucket->getChunksCollection();
            if ($change === null) {
                return $collection->deleteMany($filter)->getDeletedCount();
            }

            return $collection->updateOne($filter, ['$set' => argument($change)])->getMatchedCount();
        default:
            clearstatcache();

            return $name($a[0]);
    }
}

/** The text without the names and the IDs that each run has. */
function stable(string $text): string
{
    $text = str_replace(DATABASE, 'DB', $text);

    return preg_replace('/(?!5f0{21}1)[0-9a-f]{24}/', 'OID', $text);
}

function thrown(Throwable $thrown): array
{
    $result = [$thrown::class, stable($thrown->getMessage())];
    if ($thrown->getPrevious() !== null) {
        $result[] = thrown($thrown->getPrevious());
    }

    return $result;
}

$cases = [];
for ($case = 0; $case < $count; $case++) {
    $options = chance(50) ? ['chunkSizeBytes' => mt_rand(1, 9)] : [];
    $bucket = $database->getGridFSBucket($options);
    $bucket->drop();
    $bucket->registerGlobalStreamWrapperAlias('alias');
    $handles = [];
    $steps = [];
    foreach (operations() as $operation) {
        if (in_array($operation[0], STREAM_OPERATIONS, true) && ! isset($handles[$operation[1]])) {
            continue;
        }

        // Two files must not have the same upload date.
        usleep(1500);
        $errors = [];
        $operation = json_decode(json_encode($operation), true);
        try {
            $result = run($bucket, $handles, $operation);
            $result = stable(Document::fromPHP(['v' => $result])->toCanonicalExtendedJSON());
        } catch (Throwable $thrown) {
            $result = thrown($thrown);
        }

        $steps[] = [$operation, $result, array_map(stable(...), $errors)];
    }

    $contents = [];
    foreach (['Files' => ['filename' => 1, '_id' => 1], 'Chunks' => ['n' => 1, 'data' => 1]] as $collection => $sort) {
        foreach ($bucket->{'get' . $collection . 'Collection'}()->find([], ['typeMap' => ARRAYS, 'sort' => $sort]) as $document) {
            $document = undated($document);
            unset($document['_id'], $document['files_id']);
            $contents[] = Document::fromPHP($document)->toCanonicalExtendedJSON();
        }
    }

    $bucket->drop();
    $cases[] = ['options' => (object) $options, 'steps' => $steps, 'contents' => $contents];
}

echo "[\n", implode(",\n", array_map(static fn (array $case): string => json_encode($case, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION), $cases)), "\n]\n";
