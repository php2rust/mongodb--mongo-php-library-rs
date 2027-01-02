//! `MongoDB\Driver\Session`.
//!
//! Upstream: none

use std::fmt;
#[expect(clippy::disallowed_types, reason = "the clones are one session")]
use std::sync::Arc;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use mongodb::ClusterTime;
use mongodb::bson::{self, Bson};
use mongodb::options::{ReadConcernLevel, SessionOptions, TransactionOptions};
use mongodb::sync::{Client, ClientSession};
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value, ops};

use super::command::object_option;
use super::error::{from_command_error, from_driver_error};
use super::observer::Observer;
use super::{ReadConcern, ReadPreference, WriteConcern};
use crate::bson::{Timestamp, TypeMap, from_php, to_php};
use crate::exception;

/// libmongoc's `MONGOC_ERROR_TRANSACTION_INVALID_STATE`.
const INVALID_STATE: i64 = 53;

/// The transaction state `getTransactionState()` names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransactionState {
    None,
    Starting,
    InProgress,
    Committed,
    Aborted,
}

struct State {
    session: Option<ClientSession>,
    transaction: TransactionState,
    transaction_options: Option<PhpArray>,
    /// The newest `operationTime` of the session's replies.
    operation_time: Option<bson::Timestamp>,
}

impl fmt::Debug for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("State")
            .field("ended", &self.session.is_none())
            .field("transaction", &self.transaction)
            .finish_non_exhaustive()
    }
}

/// `MongoDB\Driver\Session`: a client session, which can run a
/// transaction. A clone is the same session.
#[derive(Debug, Clone)]
#[expect(clippy::disallowed_types, reason = "the clones are one session")]
pub struct Session {
    state: Arc<Mutex<State>>,
    observer: Observer,
    causal_consistency: bool,
    default_options: PhpArray,
    /// The concerns and the read preference of the manager.
    inherited: PhpArray,
}

/// The error of a transaction method in the wrong state.
fn invalid_state(message: &str) -> Thrown {
    Thrown::new(exception::RUNTIME_EXCEPTION, message, INVALID_STATE)
}

/// `$options[$name]` as a boolean, if the option is there.
fn flag(options: &PhpArray, name: &str) -> Option<bool> {
    options.get(&Key::from(name)).map(Value::is_truthy)
}

/// The transaction options that are set, checked as the extension does.
fn checked_transaction_options(options: &PhpArray) -> Result<PhpArray, Thrown> {
    let mut checked = PhpArray::new();
    if let Some(value) = options.get(&Key::from("maxCommitTimeMS")) {
        let ms = ops::to_int(value);
        if ms < 0 {
            return Err(exception::invalid_argument(format!(
                "Expected \"maxCommitTimeMS\" option to be >= 0, {ms} given"
            )));
        }
        if ms > 0 {
            checked.insert("maxCommitTimeMS", Value::Int(ms));
        }
    }
    object_option::<ReadConcern>(options, "readConcern", ReadConcern::CLASS)?;
    object_option::<ReadPreference>(options, "readPreference", ReadPreference::CLASS)?;
    object_option::<WriteConcern>(options, "writeConcern", WriteConcern::CLASS)?;
    for name in ["readConcern", "readPreference", "writeConcern"] {
        if let Some(value) = options.get(&Key::from(name)) {
            if value.is_null() {
                return Err(exception::invalid_argument(format!(
                    "Expected \"{name}\" option to be MongoDB\\Driver\\{}{}, null given",
                    name[..1].to_ascii_uppercase(),
                    &name[1..]
                )));
            }
            checked.insert(name, value.clone());
        }
    }
    Ok(checked)
}

/// The driver's read concern level.
fn driver_level(level: &str) -> ReadConcernLevel {
    match level {
        ReadConcern::LOCAL => ReadConcernLevel::Local,
        ReadConcern::MAJORITY => ReadConcernLevel::Majority,
        ReadConcern::LINEARIZABLE => ReadConcernLevel::Linearizable,
        ReadConcern::AVAILABLE => ReadConcernLevel::Available,
        ReadConcern::SNAPSHOT => ReadConcernLevel::Snapshot,
        other => ReadConcernLevel::Custom(other.to_owned()),
    }
}

/// The driver's options for checked transaction options.
fn driver_transaction_options(options: &PhpArray) -> Result<TransactionOptions, Thrown> {
    let mut transaction = TransactionOptions::default();
    if let Some(Value::Int(ms)) = options.get(&Key::from("maxCommitTimeMS")) {
        transaction.max_commit_time = u64::try_from(*ms).ok().map(Duration::from_millis);
    }
    if let Some(concern) = object_option::<ReadConcern>(options, "readConcern", ReadConcern::CLASS)?
    {
        transaction.read_concern = concern.level().map(|level| driver_level(level).into());
    }
    // libmongoc refuses another read preference for reads only, the Rust
    // driver for each command. `ExecuteOptions` checks the reads.
    transaction.selection_criteria = Some(ReadPreference::default().criteria());
    if let Some(concern) =
        object_option::<WriteConcern>(options, "writeConcern", WriteConcern::CLASS)?
    {
        if !concern.is_acknowledged() {
            return Err(invalid_state(
                "Transactions do not support unacknowledged write concern",
            ));
        }
        transaction.write_concern = Some(concern.driver());
    }
    Ok(transaction)
}

impl Session {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\Session";

    /// `Manager::startSession($options)`: `causalConsistency` (default
    /// `true`), `snapshot` and `defaultTransactionOptions`.
    pub(crate) fn start(
        client: &Client,
        observer: Observer,
        inherited: PhpArray,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let causal = flag(options, "causalConsistency");
        let snapshot = flag(options, "snapshot").unwrap_or(false);
        if causal == Some(true) && snapshot {
            return Err(exception::invalid_argument(
                "Only one of \"causalConsistency\" and \"snapshot\" can be enabled",
            ));
        }
        let default_options = match options.get(&Key::from("defaultTransactionOptions")) {
            None => PhpArray::new(),
            Some(Value::Array(defaults)) => checked_transaction_options(defaults)?,
            Some(other) => {
                return Err(exception::invalid_argument(format!(
                    "Expected \"defaultTransactionOptions\" option to be an array, {} given",
                    other.debug_type()
                )));
            }
        };
        let causal_consistency = causal.unwrap_or(!snapshot);
        let mut session_options = SessionOptions::default();
        session_options.causal_consistency = Some(causal_consistency);
        session_options.snapshot = Some(snapshot);
        let session = client
            .start_session()
            .with_options(session_options)
            .run()
            .map_err(|error| from_driver_error(&error))?;
        #[expect(clippy::disallowed_types, reason = "the clones are one session")]
        let state = Arc::new(Mutex::new(State {
            session: Some(session),
            transaction: TransactionState::None,
            transaction_options: None,
            operation_time: None,
        }));
        Ok(Self {
            state,
            observer,
            causal_consistency,
            default_options,
            inherited,
        })
    }

    fn state(&self) -> Result<MutexGuard<'_, State>, Thrown> {
        self.state
            .lock()
            .map_err(|_| exception::runtime("The session is unusable after a panic"))
    }

    /// The state for `method`, if the session has not ended.
    fn active(&self, method: &str) -> Result<MutexGuard<'_, State>, Thrown> {
        let state = self.state()?;
        if state.session.is_none() {
            return Err(exception::logic(format!(
                "Cannot call '{method}', as the session has already been ended."
            )));
        }
        Ok(state)
    }

    /// Runs `f` with the driver's session.
    pub(crate) fn with<T>(
        &self,
        f: impl FnOnce(&mut ClientSession) -> Result<T, Thrown>,
    ) -> Result<T, Thrown> {
        let mut state = self.state()?;
        if state.transaction == TransactionState::Starting {
            state.transaction = TransactionState::InProgress;
        } else if matches!(
            state.transaction,
            TransactionState::Committed | TransactionState::Aborted
        ) {
            state.transaction = TransactionState::None;
        }
        let session = state
            .session
            .as_mut()
            .ok_or_else(|| exception::logic("Cannot use ended session"))?;
        let result = f(session);
        drop(state);
        result
    }

    /// `isInTransaction()`: `false` after the commit or the abort.
    pub fn is_in_transaction(&self) -> bool {
        self.state().is_ok_and(|state| {
            matches!(
                state.transaction,
                TransactionState::Starting | TransactionState::InProgress
            )
        })
    }

    /// The operation time that a read must wait for, in a session with
    /// causal consistency and no transaction.
    pub(crate) fn after_cluster_time(&self) -> Option<bson::Timestamp> {
        if !self.causal_consistency || self.is_in_transaction() {
            return None;
        }
        self.state().ok()?.operation_time
    }

    /// Keeps the `operationTime` of a reply.
    pub(crate) fn record_reply(&self, reply: &bson::Document) {
        if let Some(Bson::Timestamp(time)) = reply.get("operationTime")
            && let Ok(mut state) = self.state()
        {
            state.operation_time = state.operation_time.max(Some(*time));
        }
    }

    /// `getTransactionOptions()`: the options of the transaction in
    /// progress.
    pub fn transaction_options(&self) -> Option<PhpArray> {
        self.state()
            .ok()
            .and_then(|state| state.transaction_options.clone())
    }

    /// Whether the transaction in progress reads only from the primary
    /// server.
    pub(crate) fn transaction_reads_primary(&self) -> bool {
        let options = self.transaction_options().unwrap_or_default();
        object_option::<ReadPreference>(&options, "readPreference", ReadPreference::CLASS)
            .ok()
            .flatten()
            .is_none_or(|preference| preference.mode() == ReadPreference::PRIMARY)
    }

    /// `startTransaction($options)`: the operations with this session are one
    /// transaction until it is committed or aborted. The options are
    /// `maxCommitTimeMS`, `readConcern`, `readPreference` and `writeConcern`.
    pub fn start_transaction(&self, options: &PhpArray) -> Result<(), Thrown> {
        let mut state = self.active("startTransaction")?;
        let own = checked_transaction_options(options)?;
        let mut checked = PhpArray::new();
        for name in [
            "maxCommitTimeMS",
            "readConcern",
            "readPreference",
            "writeConcern",
        ] {
            let name = Key::from(name);
            if let Some(value) = [&own, &self.default_options, &self.inherited]
                .into_iter()
                .find_map(|options| options.get(&name))
            {
                checked.insert(name, value.clone());
            }
        }
        if matches!(
            state.transaction,
            TransactionState::Starting | TransactionState::InProgress
        ) {
            return Err(invalid_state("Transaction already in progress"));
        }
        let driver_options = driver_transaction_options(&checked)?;
        if let Some(session) = state.session.as_mut() {
            session
                .start_transaction()
                .with_options(driver_options)
                .run()
                .map_err(|error| from_driver_error(&error))?;
            self.observer.count_transaction(session)?;
        }
        state.transaction = TransactionState::Starting;
        state.transaction_options = Some(checked);
        drop(state);
        Ok(())
    }

    /// `commitTransaction()`: an error when no transaction was started, or it
    /// was aborted.
    pub fn commit_transaction(&self) -> Result<(), Thrown> {
        self.observer.observe(|_| {
            let mut state = self.active("commitTransaction")?;
            match state.transaction {
                TransactionState::None => return Err(invalid_state("No transaction started")),
                TransactionState::Aborted => {
                    return Err(invalid_state(
                        "Cannot call commitTransaction after calling abortTransaction",
                    ));
                }
                _ => state.transaction = TransactionState::Committed,
            }
            state.transaction_options = None;
            if let Some(session) = state.session.as_mut() {
                session.commit_transaction().run().map_err(|error| {
                    self.observer.note_error(session, &error);
                    from_command_error(&error, "commitTransaction", "admin")
                })?;
            }
            drop(state);
            Ok(())
        })
    }

    /// `abortTransaction()`. An error of the server is ignored.
    pub fn abort_transaction(&self) -> Result<(), Thrown> {
        self.observer.observe(|_| {
            let mut state = self.active("abortTransaction")?;
            match state.transaction {
                TransactionState::None => return Err(invalid_state("No transaction started")),
                TransactionState::Committed => {
                    return Err(invalid_state(
                        "Cannot call abortTransaction after calling commitTransaction",
                    ));
                }
                TransactionState::Aborted => {
                    return Err(invalid_state("Cannot call abortTransaction twice"));
                }
                _ => state.transaction = TransactionState::Aborted,
            }
            state.transaction_options = None;
            if let Some(session) = state.session.as_mut()
                && let Err(error) = session.abort_transaction().run()
            {
                self.observer.note_error(session, &error);
            }
            drop(state);
            Ok(())
        })
    }

    /// `endSession()`: a transaction that has not ended is aborted.
    pub fn end_session(&self) {
        if self.is_in_transaction() {
            drop(self.abort_transaction());
        }
        if let Ok(mut state) = self.state() {
            state.session = None;
        }
    }

    /// `isDirty()`: a command of the session had a network error.
    pub fn is_dirty(&self) -> bool {
        self.state().is_ok_and(|state| {
            let session = state.session.as_ref();
            session.is_some_and(|session| self.observer.is_dirty(session))
        })
    }

    /// `getTransactionState()`: `none`, `starting`, `in_progress`, `committed`
    /// or `aborted`.
    pub fn transaction_state(&self) -> &'static str {
        match self.state().map(|state| state.transaction) {
            Ok(TransactionState::Starting) => "starting",
            Ok(TransactionState::InProgress) => "in_progress",
            Ok(TransactionState::Committed) => "committed",
            Ok(TransactionState::Aborted) => "aborted",
            _ => "none",
        }
    }

    /// `getLogicalSessionId()`: `{id: <UUID>}`.
    pub fn logical_session_id(&self) -> Result<Value, Thrown> {
        let state = self.active("getLogicalSessionId")?;
        state.session.as_ref().map_or(Ok(Value::Null), |session| {
            to_php(session.id(), &TypeMap::default())
        })
    }

    /// `getClusterTime()`: the newest cluster time that the session knows, or
    /// `null`.
    pub fn cluster_time(&self) -> Result<Value, Thrown> {
        let state = self.active("getClusterTime")?;
        state
            .session
            .as_ref()
            .and_then(ClientSession::cluster_time)
            .and_then(|time| bson::serialize_to_document(time).ok())
            .map_or(Ok(Value::Null), |time| to_php(&time, &TypeMap::default()))
    }

    /// `getOperationTime()`: the newest operation time that the session knows,
    /// or `null`.
    pub fn operation_time(&self) -> Result<Value, Thrown> {
        let state = self.active("getOperationTime")?;
        Ok(state
            .operation_time
            .map_or(Value::Null, |time| Timestamp::from_bson(time).object()))
    }

    /// `advanceClusterTime($clusterTime)`: takes the cluster time of another
    /// session.
    pub fn advance_cluster_time(&self, time: &Value) -> Result<(), Thrown> {
        let document = from_php(time)?;
        let mut state = self.active("advanceClusterTime")?;
        if let Ok(time) = bson::deserialize_from_document::<ClusterTime>(document)
            && let Some(session) = state.session.as_mut()
        {
            session.advance_cluster_time(&time);
        }
        drop(state);
        Ok(())
    }

    /// `advanceOperationTime($operationTime)`: takes the operation time of
    /// another session, if it is later than that of this session.
    pub fn advance_operation_time(&self, time: &Value) -> Result<(), Thrown> {
        let time = from_php(&Value::Array(PhpArray::from_iter([("t", time.clone())])))?;
        let mut state = self.active("advanceOperationTime")?;
        if let Some(Bson::Timestamp(time)) = time.get("t") {
            state.operation_time = state.operation_time.max(Some(*time));
        }
        drop(state);
        Ok(())
    }
}

impl PhpObject for Session {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        let ended = || Value::Null;
        PhpArray::from_iter([
            (
                "logicalSessionId",
                self.logical_session_id().unwrap_or_else(|_| ended()),
            ),
            (
                "clusterTime",
                self.cluster_time().unwrap_or_else(|_| ended()),
            ),
            ("causalConsistency", Value::Bool(self.causal_consistency)),
            (
                "operationTime",
                self.operation_time().unwrap_or_else(|_| ended()),
            ),
            ("server", Value::Null),
            ("inTransaction", Value::Bool(self.is_in_transaction())),
            ("transactionState", Value::from(self.transaction_state())),
            (
                "transactionOptions",
                self.transaction_options().map_or(Value::Null, Value::Array),
            ),
        ])
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let first = arguments.first();
        Some(match name.to_ascii_lowercase().as_str() {
            "isintransaction" => Ok(Value::Bool(self.is_in_transaction())),
            "gettransactionoptions" => {
                Ok(self.transaction_options().map_or(Value::Null, Value::Array))
            }
            "gettransactionstate" => Ok(Value::from(self.transaction_state())),
            "getlogicalsessionid" => self.logical_session_id(),
            "getclustertime" => self.cluster_time(),
            "getoperationtime" => self.operation_time(),
            "advanceclustertime" => {
                let none = StdClass::object(PhpArray::new());
                self.advance_cluster_time(first.unwrap_or(&none))
                    .map(|()| Value::Null)
            }
            "advanceoperationtime" => self
                .advance_operation_time(first.unwrap_or(&Value::Null))
                .map(|()| Value::Null),
            "starttransaction" => {
                let options = match first {
                    Some(Value::Array(options)) => options.clone(),
                    _ => PhpArray::new(),
                };
                self.start_transaction(&options).map(|()| Value::Null)
            }
            "committransaction" => self.commit_transaction().map(|()| Value::Null),
            "aborttransaction" => self.abort_transaction().map(|()| Value::Null),
            "endsession" => {
                self.end_session();
                Ok(Value::Null)
            }
            "getserver" => Ok(Value::Null),
            "isdirty" => Ok(Value::Bool(self.is_dirty())),
            _ => return None,
        })
    }
}
