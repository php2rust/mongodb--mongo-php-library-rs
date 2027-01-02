//! `MongoDB\Operation\WithTransaction`: runs a callback in a transaction,
//! and runs it again after an error that passes.
//!
//! Upstream: mongodb/mongodb src/Operation/WithTransaction.php

use std::time::{Duration, Instant};
use std::{fmt, thread};

use php2rs_compatibility_tools::value::random::random_int;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, numeric};
use php2rs_ext_mongodb::driver::{Session, has_error_label};
use php2rs_ext_mongodb::exception::{RUNTIME_EXCEPTION, is_a};

/// The callback, which receives the session.
type Callback<'a> = Box<dyn FnMut(&Session) -> Result<(), Thrown> + 'a>;
/// Gives a number from 0 to 1.
type JitterGenerator = Box<dyn Fn() -> f64>;

/// The largest integer that a float holds without a loss.
const LARGEST: i64 = 1 << 53;

/// `MongoDB\Operation\WithTransaction`: runs a callback in a transaction, and
/// runs it again after an error that passes.
pub struct WithTransaction<'a> {
    callback: Callback<'a>,
    transaction_options: PhpArray,
    jitter_generator: Option<JitterGenerator>,
}

impl fmt::Debug for WithTransaction<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WithTransaction")
            .field("transaction_options", &self.transaction_options)
            .finish_non_exhaustive()
    }
}

impl<'a> WithTransaction<'a> {
    const BACKOFF_INITIAL: f64 = 5.0;
    const BACKOFF_MAX: f64 = 500.0;
    const MAX_TIME: Duration = Duration::from_secs(120);

    /// `new WithTransaction($callback, $transactionOptions)`.
    pub fn new(
        callback: impl FnMut(&Session) -> Result<(), Thrown> + 'a,
        transaction_options: &PhpArray,
    ) -> Self {
        Self {
            callback: Box::new(callback),
            transaction_options: transaction_options.clone(),
            jitter_generator: None,
        }
    }

    /// Sets the generator of the random part of each wait, from 0 to 1 (a
    /// private property upstream, which its tests set with reflection).
    #[doc(hidden)]
    pub fn set_jitter_generator(&mut self, generator: impl Fn() -> f64 + 'static) {
        self.jitter_generator = Some(Box::new(generator));
    }

    /// `execute($session)`: commits the transaction, unless the callback
    /// ended it.
    pub fn execute(&mut self, session: &Session) -> Result<(), Thrown> {
        let start = Instant::now();
        let mut attempt = 0;
        loop {
            attempt += 1;
            session.start_transaction(&self.transaction_options)?;
            if let Err(thrown) = (self.callback)(session) {
                self.check_for_retryable_error(session, thrown, start, attempt)?;
                continue;
            }
            // The callback ended the transaction itself.
            if !session.is_in_transaction() {
                return Ok(());
            }
            if self.commit_transaction(session, start, attempt)? {
                return Ok(());
            }
        }
    }

    /// Waits before the next attempt, or throws the error when the time
    /// limit does not leave enough time.
    fn backoff(&self, thrown: Thrown, start: Instant, attempt: i32) -> Result<(), Thrown> {
        let wait = self.compute_backoff(attempt)?;
        if is_time_limit_exceeded(start, wait) {
            return Err(thrown);
        }
        thread::sleep(wait);
        Ok(())
    }

    /// Returns when the whole transaction can run again.
    fn check_for_retryable_error(
        &self,
        session: &Session,
        thrown: Thrown,
        start: Instant,
        attempt: i32,
    ) -> Result<(), Thrown> {
        if session.is_in_transaction() {
            session.abort_transaction()?;
        }
        if is_a(&thrown.class, RUNTIME_EXCEPTION)
            && has_error_label(&thrown, "TransientTransactionError")
            && !is_time_limit_exceeded(start, Duration::ZERO)
        {
            return self.backoff(thrown, start, attempt);
        }
        Err(thrown)
    }

    /// Whether the commit succeeded; `false` when the transaction must run
    /// again.
    fn commit_transaction(
        &self,
        session: &Session,
        start: Instant,
        attempt: i32,
    ) -> Result<bool, Thrown> {
        loop {
            let Err(thrown) = session.commit_transaction() else {
                return Ok(true);
            };
            if !is_a(&thrown.class, RUNTIME_EXCEPTION)
                || is_time_limit_exceeded(start, Duration::ZERO)
            {
                return Err(thrown);
            }
            // 50 is MaxTimeMSExpired.
            if thrown.code != 50 && has_error_label(&thrown, "UnknownTransactionCommitResult") {
                continue;
            }
            if has_error_label(&thrown, "TransientTransactionError") {
                self.backoff(thrown, start, attempt)?;
                return Ok(false);
            }
            return Err(thrown);
        }
    }

    /// `computeBackoffMs()`.
    fn compute_backoff(&self, attempt: i32) -> Result<Duration, Thrown> {
        let longest = (Self::BACKOFF_INITIAL * 1.5_f64.powi(attempt)).min(Self::BACKOFF_MAX);
        let ms = numeric::float_to_int((self.jitter()? * longest).floor());
        Ok(Duration::from_millis(u64::try_from(ms).unwrap_or(0)))
    }

    /// `getJitter()`: a random number from 0 to 1.
    fn jitter(&self) -> Result<f64, Thrown> {
        if let Some(generator) = &self.jitter_generator {
            return Ok(generator());
        }
        #[expect(clippy::cast_precision_loss, reason = "at most 2^53")]
        Ok(random_int(0, LARGEST)? as f64 / LARGEST as f64)
    }
}

/// `isTransactionTimeLimitExceeded()`.
fn is_time_limit_exceeded(start: Instant, wait: Duration) -> bool {
    start.elapsed() + wait >= WithTransaction::MAX_TIME
}

/// Upstream: mongodb/mongodb tests/Operation/WithTransactionTest.php. Its
/// tests use reflection for private members.
#[cfg(test)]
#[expect(non_snake_case, reason = "test code: PHPUnit's test names")]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn operation() -> WithTransaction<'static> {
        WithTransaction::new(|_| Ok(()), &PhpArray::new())
    }

    #[test]
    fn testComputeBackoffMS() {
        let mut operation = operation();
        operation.set_jitter_generator(|| 1.0);
        for (expected, attempt) in [
            (7, 1),
            (11, 2),
            (16, 3),
            (25, 4),
            (37, 5),
            (288, 10),
            (432, 11),
            // The maximum of 500 ms, after 12 attempts.
            (500, 12),
            (500, 20),
        ] {
            assert_eq!(
                Duration::from_millis(expected),
                operation.compute_backoff(attempt).unwrap()
            );
        }
    }

    #[test]
    fn testComputeBackoffMSUsesRandom() {
        let operation = operation();
        let results: HashSet<_> = (0..=5)
            .map(|_| operation.compute_backoff(13).unwrap())
            .collect();
        assert!(results.len() > 1, "{results:?}");
    }

    #[test]
    fn testJitter() {
        let operation = operation();
        for _ in 0..100 {
            assert!((0.0..=1.0).contains(&operation.jitter().unwrap()));
        }
    }
}
