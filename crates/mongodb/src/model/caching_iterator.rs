//! `MongoDB\Model\CachingIterator`: an iterator that keeps what it read, so
//! it can be counted and rewound (as a cursor cannot).
//!
//! Upstream: mongodb/mongodb src/Model/CachingIterator.php

use std::fmt;
use std::sync::{Mutex, MutexGuard};

use php2rs_compatibility_tools::value::iteration::{PairsIterator, PhpIterator};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use crate::exception;

/// Whether the inner iterator has more items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Inner {
    Open,
    Exhausted,
}

struct State {
    items: Vec<(Value, Value)>,
    position: usize,
    iterator: Box<dyn PhpIterator + Send>,
    inner: Inner,
    advanced: bool,
}

impl State {
    /// `storeCurrentItem()`.
    fn store_current_item(&mut self) -> Result<(), Thrown> {
        if !self.iterator.valid()? {
            self.inner = Inner::Exhausted;
            return Ok(());
        }
        let key = self.iterator.key()?;
        let value = self.iterator.current()?;
        self.items.push((key, value));
        Ok(())
    }

    /// `advanceIterator()`.
    fn advance_iterator(&mut self) -> Result<(), Thrown> {
        self.advanced = true;
        self.iterator.next()?;
        self.store_current_item()
    }

    /// `exhaustIterator()`.
    fn exhaust_iterator(&mut self) -> Result<(), Thrown> {
        while self.inner != Inner::Exhausted {
            self.advance_iterator()?;
        }
        Ok(())
    }

    fn current_item(&self) -> Option<&(Value, Value)> {
        self.items.get(self.position)
    }
}

/// `MongoDB\Model\CachingIterator`: an iterator that keeps what it read, so it
/// can be counted and rewound (as a cursor cannot).
pub struct CachingIterator(Mutex<State>);

impl fmt::Debug for CachingIterator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CachingIterator").finish_non_exhaustive()
    }
}

impl CachingIterator {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Model\\CachingIterator";

    /// `new CachingIterator($traversable)`: rewinds the iterator and reads
    /// its first item.
    pub fn new(mut iterator: Box<dyn PhpIterator + Send>) -> Result<Self, Thrown> {
        iterator.rewind()?;
        let mut state = State {
            items: Vec::new(),
            position: 0,
            iterator,
            inner: Inner::Open,
            advanced: false,
        };
        state.store_current_item()?;
        Ok(Self(Mutex::new(state)))
    }

    fn state(&self) -> Result<MutexGuard<'_, State>, Thrown> {
        self.0
            .lock()
            .map_err(|_| exception::runtime("The iterator is unusable after a panic"))
    }

    /// `count()`: reads every remaining item.
    pub fn count(&self) -> Result<i64, Thrown> {
        let mut state = self.state()?;
        state.exhaust_iterator()?;
        Ok(i64::try_from(state.items.len()).unwrap_or(i64::MAX))
    }

    /// `current()`.
    pub fn current(&self) -> Result<Value, Thrown> {
        Ok(self
            .state()?
            .current_item()
            .map_or(Value::Null, |(_, value)| value.clone()))
    }

    /// `key()`.
    pub fn key(&self) -> Result<Value, Thrown> {
        Ok(self
            .state()?
            .current_item()
            .map_or(Value::Null, |(key, _)| key.clone()))
    }

    /// `next()`.
    pub fn next(&self) -> Result<(), Thrown> {
        let mut state = self.state()?;
        if state.inner != Inner::Exhausted {
            state.advance_iterator()?;
        }
        state.position += 1;
        drop(state);
        Ok(())
    }

    /// `rewind()`: reads the rest first if the inner iterator has moved,
    /// so later iterations see every item.
    pub fn rewind(&self) -> Result<(), Thrown> {
        let mut state = self.state()?;
        if state.advanced {
            state.exhaust_iterator()?;
        }
        state.position = 0;
        drop(state);
        Ok(())
    }

    /// `valid()`: the current key is not `null`.
    pub fn valid(&self) -> Result<bool, Thrown> {
        Ok(!self.key()?.is_null())
    }

    /// Every item (from the start), as `iterator_to_array()` gives them.
    pub fn to_vec(&self) -> Result<Vec<(Value, Value)>, Thrown> {
        let mut state = self.state()?;
        state.exhaust_iterator()?;
        Ok(state.items.clone())
    }

    /// Every value, in order.
    pub fn values(&self) -> Result<Vec<Value>, Thrown> {
        Ok(self.to_vec()?.into_iter().map(|(_, value)| value).collect())
    }

    /// The iterator as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

/// The `\Iterator` of `foreach` on a `CachingIterator`.
struct Foreach<'a>(&'a CachingIterator);

impl PhpIterator for Foreach<'_> {
    fn rewind(&mut self) -> Result<(), Thrown> {
        self.0.rewind()
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        self.0.valid()
    }

    fn current(&mut self) -> Result<Value, Thrown> {
        self.0.current()
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        self.0.key()
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.0.next()
    }
}

impl PhpObject for CachingIterator {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        ["Countable", "Iterator", "Traversable"]
            .iter()
            .any(|interface| interface.eq_ignore_ascii_case(class.trim_start_matches('\\')))
    }

    fn php_count(&self) -> Option<Result<i64, Thrown>> {
        Some(self.count())
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        let mut pairs = Vec::new();
        let mut iterator = Foreach(self);
        let result = (|| {
            iterator.rewind()?;
            while iterator.valid()? {
                pairs.push((iterator.key()?, iterator.current()?));
                iterator.next()?;
            }
            Ok(pairs)
        })();
        Some(result)
    }

    fn iterator(&self) -> Option<Result<Box<dyn PhpIterator>, Thrown>> {
        Some(
            self.traverse()?
                .map(|pairs| Box::new(PairsIterator::new(pairs)) as Box<dyn PhpIterator>),
        )
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(match name.to_ascii_lowercase().as_str() {
            "count" => self.count().map(Value::Int),
            "current" => self.current(),
            "key" => self.key(),
            "next" => self.next().map(|()| Value::Null),
            "rewind" => self.rewind().map(|()| Value::Null),
            "valid" => self.valid().map(Value::Bool),
            _ => return None,
        })
    }
}
