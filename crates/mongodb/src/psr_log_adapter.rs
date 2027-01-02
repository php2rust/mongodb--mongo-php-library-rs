//! `MongoDB\PsrLogAdapter`: gives the log messages of the driver and of
//! this library to PSR-3 loggers. The loggers belong to the thread, as a
//! PHP request has one thread.
//!
//! Upstream: mongodb/mongodb src/PsrLogAdapter.php

#![expect(
    clippy::disallowed_types,
    reason = "a logger is one PHP object that its caller keeps, and the driver shares the subscriber"
)]

use std::cell::RefCell;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_ext_mongodb::driver::monitoring::{
    LogSubscriber, SharedLogSubscriber, add_log_subscriber, log_level, remove_log_subscriber,
};
use psr_log::{LogLevel, SharedLogger, context};

use crate::exception;

/// The loggers, and the subscriber while there is one.
#[derive(Default)]
struct Loggers {
    loggers: Vec<SharedLogger>,
    subscriber: Option<SharedLogSubscriber>,
}

thread_local! {
    static LOGGERS: RefCell<Loggers> = RefCell::default();
}

/// `MongoDB\PsrLogAdapter`: gives the log messages of the driver and of this
/// library to PSR-3 loggers. The loggers belong to the thread, as a PHP request
/// has one thread.
#[derive(Debug, Clone, Copy)]
pub struct PsrLogAdapter;

impl PsrLogAdapter {
    /// `PsrLogAdapter::EMERGENCY`.
    pub const EMERGENCY: i64 = 0;
    /// `PsrLogAdapter::ALERT`.
    pub const ALERT: i64 = 1;
    /// `PsrLogAdapter::CRITICAL`.
    pub const CRITICAL: i64 = 2;
    /// `PsrLogAdapter::ERROR`.
    pub const ERROR: i64 = 3;
    /// `PsrLogAdapter::WARN`.
    pub const WARN: i64 = 4;
    /// `PsrLogAdapter::NOTICE`.
    pub const NOTICE: i64 = 5;
    /// `PsrLogAdapter::INFO`.
    pub const INFO: i64 = 6;
    /// `PsrLogAdapter::DEBUG`.
    pub const DEBUG: i64 = 7;
    /// `PsrLogAdapter::TRACE`: PSR-3 has no such level, so the loggers
    /// receive "debug".
    pub const TRACE: i64 = 8;

    /// `PsrLogAdapter::addLogger($logger)`.
    pub fn add_logger(logger: SharedLogger) {
        LOGGERS.with_borrow_mut(|state| {
            if !state
                .loggers
                .iter()
                .any(|known| Arc::ptr_eq(known, &logger))
            {
                state.loggers.push(logger);
            }
            let subscriber = state.subscriber.get_or_insert_with(|| Arc::new(Self));
            add_log_subscriber(Arc::clone(subscriber));
        });
    }

    /// `PsrLogAdapter::removeLogger($logger)`.
    pub fn remove_logger(logger: &SharedLogger) {
        LOGGERS.with_borrow_mut(|state| {
            state.loggers.retain(|known| !Arc::ptr_eq(known, logger));
            if state.loggers.is_empty()
                && let Some(subscriber) = &state.subscriber
            {
                remove_log_subscriber(subscriber);
            }
        });
    }

    /// `PsrLogAdapter::writeLog($specLevel, $domain, $message)`.
    pub fn write_log(spec_level: i64, domain: &str, message: &str) -> Result<(), Thrown> {
        let level = match spec_level {
            Self::EMERGENCY => LogLevel::Emergency,
            Self::ALERT => LogLevel::Alert,
            Self::CRITICAL => LogLevel::Critical,
            Self::ERROR => LogLevel::Error,
            Self::WARN => LogLevel::Warning,
            Self::NOTICE => LogLevel::Notice,
            Self::INFO => LogLevel::Info,
            Self::DEBUG | Self::TRACE => LogLevel::Debug,
            _ => {
                return Err(unexpected_level(
                    (Self::EMERGENCY, Self::TRACE),
                    spec_level,
                    domain,
                    message,
                ));
            }
        };
        log(level, domain, message);
        Ok(())
    }
}

fn unexpected_level(range: (i64, i64), level: i64, domain: &str, message: &str) -> Thrown {
    let (first, last) = range;
    exception::unexpected_value(format!(
        "Expected level to be >= {first} and <= {last}, {level} given for domain \"{domain}\" and message: {message}"
    ))
}

fn log(level: LogLevel, domain: &str, message: &str) {
    // A logger can add or remove loggers.
    for logger in LOGGERS.with_borrow(|state| state.loggers.clone()) {
        logger.log(level, message, context([("domain", domain)]));
    }
}

impl LogSubscriber for PsrLogAdapter {
    fn log(&self, level: i64, domain: &str, message: &str) -> Result<(), Thrown> {
        let psr_level = match level {
            // libmongoc's "critical" is less severe than its "error".
            log_level::ERROR | log_level::CRITICAL => LogLevel::Error,
            log_level::WARNING => LogLevel::Warning,
            log_level::MESSAGE => LogLevel::Notice,
            log_level::INFO => LogLevel::Info,
            log_level::DEBUG => LogLevel::Debug,
            _ => {
                return Err(unexpected_level(
                    (log_level::ERROR, log_level::DEBUG),
                    level,
                    domain,
                    message,
                ));
            }
        };
        log(psr_level, domain, message);
        Ok(())
    }
}
