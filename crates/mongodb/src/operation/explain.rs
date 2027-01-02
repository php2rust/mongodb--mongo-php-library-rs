//! `MongoDB\Operation\Explain`: the `explain` command for an operation.
//!
//! Upstream: mongodb/mongodb src/Operation/Explain.php src/Operation/Explainable.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;

use super::{Check, command_result, pick, run_raw_command};

/// `MongoDB\Operation\Explainable`: an operation that `explain` accepts.
pub trait Explainable {
    /// `getCommandDocument()`: the command to explain.
    fn command_document(&self) -> Result<PhpArray, Thrown>;
}

macro_rules! explainable {
    ($($operation:ident => |$this:ident| $document:expr),* $(,)?) => {
        $(impl Explainable for super::$operation {
            fn command_document(&self) -> Result<PhpArray, Thrown> {
                let $this = self;
                $document
            }
        })*
    };
}

explainable! {
    Aggregate => |this| Ok(Self::command_document(this)),
    Count => |this| Ok(Self::command_document(this)),
    Delete => |this| Ok(Self::command_document(this)),
    DeleteMany => |this| Ok(Self::command_document(this)),
    DeleteOne => |this| Ok(Self::command_document(this)),
    Distinct => |this| Ok(Self::command_document(this)),
    EstimatedDocumentCount => |this| Self::command_document(this),
    Find => |this| Ok(Self::command_document(this)),
    FindAndModify => |this| Self::command_document(this),
    FindOne => |this| Ok(Self::command_document(this)),
    FindOneAndDelete => |this| Self::command_document(this),
    FindOneAndReplace => |this| Self::command_document(this),
    FindOneAndUpdate => |this| Self::command_document(this),
    Update => |this| Self::command_document(this),
    UpdateMany => |this| Self::command_document(this),
    UpdateOne => |this| Self::command_document(this),
}

/// `MongoDB\Operation\Explain`: the `explain` command for an operation.
#[derive(Debug, Clone)]
pub struct Explain {
    database_name: String,
    command: PhpArray,
    options: PhpArray,
}

impl Explain {
    /// `Explain::VERBOSITY_ALL_PLANS`.
    pub const VERBOSITY_ALL_PLANS: &'static str = "allPlansExecution";
    /// `Explain::VERBOSITY_EXEC_STATS`.
    pub const VERBOSITY_EXEC_STATS: &'static str = "executionStats";
    /// `Explain::VERBOSITY_QUERY`.
    pub const VERBOSITY_QUERY: &'static str = "queryPlanner";

    /// `new Explain($databaseName, $explainable, $options)`: `comment`,
    /// `readPreference`, `session`, `typeMap` and `verbosity`.
    pub fn new(
        database_name: &str,
        explainable: &dyn Explainable,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let check = Check(options);
        check.read_preference()?;
        check.session()?;
        check.type_map()?;
        check.string("verbosity")?;
        Ok(Self {
            database_name: database_name.to_owned(),
            command: explainable.command_document()?,
            options: options.clone(),
        })
    }

    /// `execute($server)`: the plan.
    pub fn execute(&self, manager: &Manager) -> Result<Value, Thrown> {
        let mut command = PhpArray::from_iter([("explain", Value::Array(self.command.clone()))]);
        for (key, value) in &pick(&self.options, &["comment", "verbosity"]) {
            command.insert(key.clone(), value.clone());
        }
        let cursor = run_raw_command(
            manager,
            &self.database_name,
            command,
            &pick(&self.options, &["readPreference", "session"]),
        )?;
        command_result(&cursor, &self.options)
    }
}
