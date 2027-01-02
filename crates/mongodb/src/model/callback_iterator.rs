//! `MongoDB\Model\CallbackIterator`: an iterator whose values a callback
//! maps.
//!
//! Upstream: mongodb/mongodb src/Model/CallbackIterator.php

use std::fmt;

use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{Thrown, Value};

/// The callback: the inner value and key to the value given.
pub type Callback = Box<dyn Fn(Value, Value) -> Result<Value, Thrown> + Send + Sync>;

/// `MongoDB\Model\CallbackIterator`: an iterator whose values a callback maps.
pub struct CallbackIterator {
    iterator: Box<dyn PhpIterator + Send>,
    callback: Callback,
}

impl fmt::Debug for CallbackIterator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallbackIterator").finish_non_exhaustive()
    }
}

impl CallbackIterator {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Model\\CallbackIterator";

    /// `new CallbackIterator($traversable, $callback)`.
    pub fn new(iterator: Box<dyn PhpIterator + Send>, callback: Callback) -> Self {
        Self { iterator, callback }
    }
}

impl PhpIterator for CallbackIterator {
    fn rewind(&mut self) -> Result<(), Thrown> {
        self.iterator.rewind()
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        self.iterator.valid()
    }

    /// `call_user_func($this->callback, $this->iterator->current(),
    /// $this->iterator->key())`.
    fn current(&mut self) -> Result<Value, Thrown> {
        let current = self.iterator.current()?;
        let key = self.iterator.key()?;
        (self.callback)(current, key)
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        self.iterator.key()
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.iterator.next()
    }
}
