//! `MongoDB\Driver\Session`.
//!
//! Upstream: none

use std::fmt;
use std::sync::{Mutex, MutexGuard};

use mongodb::sync::ClientSession;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use super::error::from_driver_error;
use crate::exception;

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
/// transaction.
#[derive(Debug)]
pub struct Session(Mutex<State>);

impl Session {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\Session";

    pub(crate) const fn new(session: ClientSession) -> Self {
        Self(Mutex::new(State {
            session: Some(session),
            transaction: TransactionState::None,
            transaction_options: None,
        }))
    }

    fn state(&self) -> Result<MutexGuard<'_, State>, Thrown> {
        self.0
            .lock()
            .map_err(|_| exception::runtime("The session is unusable after a panic"))
    }

    /// Runs `f` with the driver's session.
    pub(crate) fn with<T>(
        &self,
        f: impl FnOnce(&mut ClientSession) -> Result<T, Thrown>,
    ) -> Result<T, Thrown> {
        let mut state = self.state()?;
        if state.transaction == TransactionState::Starting {
            state.transaction = TransactionState::InProgress;
        }
        let session = state
            .session
            .as_mut()
            .ok_or_else(|| exception::logic("Cannot use ended session"))?;
        let result = f(session);
        drop(state);
        result
    }

    /// `isInTransaction()`.
    pub fn is_in_transaction(&self) -> bool {
        self.state().is_ok_and(|state| {
            matches!(
                state.transaction,
                TransactionState::Starting | TransactionState::InProgress
            )
        })
    }

    /// `getTransactionOptions()`.
    pub fn transaction_options(&self) -> Option<PhpArray> {
        self.state()
            .ok()
            .and_then(|state| state.transaction_options.clone())
    }

    /// `startTransaction($options)`.
    pub fn start_transaction(&self, options: &PhpArray) -> Result<(), Thrown> {
        let mut state = self.state()?;
        if matches!(
            state.transaction,
            TransactionState::Starting | TransactionState::InProgress
        ) {
            return Err(exception::runtime("Transaction already in progress"));
        }
        let session = state
            .session
            .as_mut()
            .ok_or_else(|| exception::logic("Cannot use ended session"))?;
        session
            .start_transaction()
            .run()
            .map_err(|error| from_driver_error(&error))?;
        state.transaction = TransactionState::Starting;
        state.transaction_options = Some(options.clone());
        drop(state);
        Ok(())
    }

    /// `commitTransaction()`.
    pub fn commit_transaction(&self) -> Result<(), Thrown> {
        let mut state = self.state()?;
        let session = state
            .session
            .as_mut()
            .ok_or_else(|| exception::logic("Cannot use ended session"))?;
        session
            .commit_transaction()
            .run()
            .map_err(|error| from_driver_error(&error))?;
        state.transaction = TransactionState::Committed;
        drop(state);
        Ok(())
    }

    /// `abortTransaction()`.
    pub fn abort_transaction(&self) -> Result<(), Thrown> {
        let mut state = self.state()?;
        let session = state
            .session
            .as_mut()
            .ok_or_else(|| exception::logic("Cannot use ended session"))?;
        session
            .abort_transaction()
            .run()
            .map_err(|error| from_driver_error(&error))?;
        state.transaction = TransactionState::Aborted;
        drop(state);
        Ok(())
    }

    /// `endSession()`.
    pub fn end_session(&self) {
        if let Ok(mut state) = self.state() {
            state.session = None;
        }
    }

    /// `getTransactionState()`.
    pub fn transaction_state(&self) -> &'static str {
        match self.state().map(|state| state.transaction) {
            Ok(TransactionState::Starting) => "starting",
            Ok(TransactionState::InProgress) => "in_progress",
            Ok(TransactionState::Committed) => "committed",
            Ok(TransactionState::Aborted) => "aborted",
            _ => "none",
        }
    }
}

impl PhpObject for Session {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(match name.to_ascii_lowercase().as_str() {
            "isintransaction" => Ok(Value::Bool(self.is_in_transaction())),
            "gettransactionoptions" => {
                Ok(self.transaction_options().map_or(Value::Null, Value::Array))
            }
            "gettransactionstate" => Ok(Value::from(self.transaction_state())),
            "starttransaction" => {
                let options = match arguments.first() {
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
            _ => return None,
        })
    }
}
