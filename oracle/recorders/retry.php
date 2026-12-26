<?php

/**
 * What the extension does when a command fails: which commands run once
 * more, with which transaction number, and what is thrown, for
 * crates/ext-mongodb/tests/retry_test.rs.
 *
 *     php oracle/recorders/retry.php > crates/ext-mongodb/tests/data/retry.json
 *
 * `MONGODB_URI` names a replica set with `enableTestCommands`; the
 * `bulkWrite` command needs MongoDB 8.0. A command is its name, its
 * transaction number (`-`: none, `new`, or `same` as before) and its result.
 */

declare(strict_types=1);

use MongoDB\Driver\BulkWrite;
use MongoDB\Driver\BulkWriteCommand;
use MongoDB\Driver\Command;
use MongoDB\Driver\Exception\RuntimeException;
use MongoDB\Driver\Manager;
use MongoDB\Driver\Monitoring\CommandFailedEvent;
use MongoDB\Driver\Monitoring\CommandStartedEvent;
use MongoDB\Driver\Monitoring\CommandSubscriber;
use MongoDB\Driver\Monitoring\CommandSucceededEvent;
use MongoDB\Driver\Query;

const LABELS = ['NoWritesPerformed', 'RetryableError', 'RetryableWriteError', 'SystemOverloadedError', 'TransientTransactionError', 'UnknownTransactionCommitResult'];

define('DATABASE', 'php2rust_retry_recorder_' . getmypid() . '_' . mt_rand());

final class Recorder implements CommandSubscriber
{
    public array $commands = [];
    private ?string $last = null;

    public function commandStarted(CommandStartedEvent $event): void
    {
        $number = isset($event->getCommand()->txnNumber) ? (string) $event->getCommand()->txnNumber : null;
        $kind = $number === null ? '-' : ($number === $this->last ? 'same' : 'new');
        $this->last = $number ?? $this->last;
        $this->commands[] = $event->getCommandName() . ' ' . $kind;
    }

    public function commandSucceeded(CommandSucceededEvent $event): void
    {
        $this->commands[array_key_last($this->commands)] .= isset($event->getReply()->writeConcernError) ? ' concern' : ' ok';
    }

    public function commandFailed(CommandFailedEvent $event): void
    {
        $this->commands[array_key_last($this->commands)] .= ' failed ' . $event->getError()->getCode();
    }
}

function thrown(Throwable $e): string
{
    $labels = $e instanceof RuntimeException ? array_filter(LABELS, $e->hasErrorLabel(...)) : [];

    return implode('|', [$e::class, $e->getCode(), strtr($e->getMessage(), [DATABASE => 'DB']), implode(',', $labels)]);
}

$bulk = static function (callable $fill): callable {
    return static function (Manager $manager, array $options = []) use ($fill): void {
        $bulk = new BulkWrite();
        $fill($bulk);
        $manager->executeBulkWrite(DATABASE . '.c', $bulk, $options);
    };
};
$bulkCommand = static function (callable $fill): callable {
    return static function (Manager $manager) use ($fill): void {
        $bulk = new BulkWriteCommand();
        $fill($bulk);
        $manager->executeBulkWriteCommand($bulk);
    };
};
$command = static fn (string $method, array $command): callable => static fn (Manager $manager) => $manager->$method(DATABASE, new Command($command));
$insert = $bulk(static fn ($b) => $b->insert(['x' => 1]));
$transaction = static fn (string $end): callable => static function (Manager $manager) use ($insert, $end): void {
    $session = $manager->startSession();
    $session->startTransaction();
    try {
        $insert($manager, ['session' => $session]);
        $session->$end();
    } finally {
        $session->endSession();
    }
};
$set = ['$set' => ['a' => 1]];
$modify = ['findAndModify' => 'c', 'query' => ['x' => 9], 'update' => $set];
$aggregate = ['aggregate' => 'c', 'pipeline' => [], 'cursor' => (object) []];
$out = array_replace($aggregate, ['pipeline' => [['$out' => 'd']]]);

$operations = [
    'insert' => ['insert', $insert],
    'updateOne' => ['update', $bulk(static fn ($b) => $b->update(['x' => 9], $set))],
    'updateMany' => ['update', $bulk(static fn ($b) => $b->update(['x' => 9], $set, ['multi' => true]))],
    'deleteOne' => ['delete', $bulk(static fn ($b) => $b->delete(['x' => 9], ['limit' => 1]))],
    'deleteMany' => ['delete', $bulk(static fn ($b) => $b->delete(['x' => 9]))],
    'mixed' => ['update', $bulk(static function ($b) use ($set): void {
        $b->insert(['x' => 1]);
        $b->update(['x' => 9], $set);
        $b->update(['x' => 9], $set, ['multi' => true]);
        $b->delete(['x' => 9], ['limit' => 1]);
    })],
    'find' => ['find', static fn (Manager $manager) => $manager->executeQuery(DATABASE . '.c', new Query([]))],
    'readCount' => ['count', $command('executeReadCommand', ['count' => 'c'])],
    'readPing' => ['ping', $command('executeReadCommand', ['ping' => 1])],
    'count' => ['count', $command('executeCommand', ['count' => 'c'])],
    'readAggregate' => ['aggregate', $command('executeReadCommand', $aggregate)],
    'readOut' => ['aggregate', $command('executeReadCommand', $out)],
    'readWriteOut' => ['aggregate', $command('executeReadWriteCommand', $out)],
    'findAndModify' => ['findAndModify', $command('executeCommand', $modify)],
    'readFindAndModify' => ['findAndModify', $command('executeReadCommand', $modify)],
    'writeFindAndModify' => ['findAndModify', $command('executeWriteCommand', $modify)],
    'readWriteFindAndModify' => ['findAndModify', $command('executeReadWriteCommand', $modify)],
    'writeInsert' => ['insert', $command('executeWriteCommand', ['insert' => 'c', 'documents' => [['x' => 1]]])],
    'commit' => ['commitTransaction', $transaction('commitTransaction')],
    'abort' => ['abortTransaction', $transaction('abortTransaction')],
    'transaction' => ['insert', $transaction('commitTransaction')],
    'bulkInsert' => ['bulkWrite', $bulkCommand(static fn ($b) => $b->insertOne(DATABASE . '.c', ['x' => 1]))],
    'bulkMany' => ['bulkWrite', $bulkCommand(static fn ($b) => $b->updateMany(DATABASE . '.c', ['x' => 9], $set))],
];

// Codes such as 91 make the driver look for the servers again, which takes
// half a second.
$label = ['errorLabels' => ['RetryableWriteError']];
$concern = ['writeConcernError' => ['code' => 64, 'errmsg' => 'concern']];
$overloaded = ['errorCode' => 462, 'errorLabels' => ['SystemOverloadedError', 'RetryableError']];
$failures = [
    'none' => null,
    'label once' => [1, ['errorCode' => 112] + $label],
    'label twice' => [2, ['errorCode' => 112] + $label],
    'server label' => [1, ['errorCode' => 91]],
    'no label' => [1, ['errorCode' => 91, 'errorLabels' => []]],
    'closed once' => [1, ['closeConnection' => true]],
    'closed twice' => [2, ['closeConnection' => true]],
    'concern once' => [1, $concern + $label],
    'concern twice' => [2, $concern + $label],
    'concern' => [1, $concern + ['errorLabels' => []]],
    'no writes' => [2, ['errorCode' => 112, 'errorLabels' => ['RetryableWriteError', 'NoWritesPerformed']]],
    'overloaded once' => [1, $overloaded],
    'overloaded' => [9, $overloaded],
    'overloaded only' => [1, ['errorCode' => 462, 'errorLabels' => ['SystemOverloadedError']]],
];
$choices = [
    [[], array_keys($failures)],
    [['retryWrites' => false], ['none', 'label once', 'overloaded once']],
    [['retryReads' => false], ['server label', 'overloaded once']],
    [['maxAdaptiveRetries' => 1], ['overloaded']],
];

$admin = new Manager(getenv('MONGODB_URI'));
$failPoint = static fn ($mode, array $data = []) => $admin->executeCommand('admin', new Command(['configureFailPoint' => 'failCommand', 'mode' => $mode] + ($data ? ['data' => $data] : [])));
$admin->executeCommand(DATABASE, new Command(['create' => 'c']));
$cases = [];
foreach ($choices as [$options, $names]) {
    foreach ($operations as $operation => [$commandName, $run]) {
        foreach ($names as $name) {
            $manager = new Manager(getenv('MONGODB_URI'), $options + ['appName' => DATABASE]);
            $manager->executeCommand('admin', new Command(['ping' => 1]));
            $recorder = new Recorder();
            $manager->addSubscriber($recorder);
            $data = null;
            if ($failures[$name] !== null) {
                [$times, $data] = $failures[$name];
                $data = ['times' => $times, 'data' => ['failCommands' => [$commandName]] + $data];
                $failPoint(['times' => $times], $data['data'] + ['appName' => DATABASE]);
            }
            try {
                $run($manager);
                $result = 'ok';
            } catch (Throwable $e) {
                $result = thrown($e);
            }
            $failPoint('off');
            $cases[] = ['operation' => $operation, 'options' => (object) $options, 'failure' => $data, 'commands' => $recorder->commands, 'result' => $result];
        }
    }
}
// A transaction that could not end would hold the database.
$admin->executeCommand('admin', new Command(['killAllSessions' => []]));
$admin->executeCommand(DATABASE, new Command(['dropDatabase' => 1]));
echo "[\n", implode(",\n", array_map(static fn (array $case): string => json_encode($case, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES), $cases)), "\n]\n";
