//! `MongoDB\Operation\CreateCollection`: the `create` command.
//!
//! Upstream: mongodb/mongodb src/Operation/CreateCollection.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;

use super::{
    Check, pick, run_command, to_object, unset_default_write_concern, write_execute_options,
};
use crate::exception;
use crate::functions::{is_pipeline, option};

/// `MongoDB\Operation\CreateCollection`: the `create` command.
#[derive(Debug, Clone)]
pub struct CreateCollection {
    database_name: String,
    collection_name: String,
    options: PhpArray,
}

impl CreateCollection {
    /// `new CreateCollection($databaseName, $collectionName, $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let check = Check(options);
        check.boolean("capped")?;
        check.document("changeStreamPreAndPostImages")?;
        check.document("clusteredIndex")?;
        check.document("collation")?;
        check.document("encryptedFields")?;
        check.integer("expireAfterSeconds")?;
        check.document("indexOptionDefaults")?;
        check.integer("max")?;
        check.max_time_ms()?;
        check.array("pipeline")?;
        check.session()?;
        check.integer("size")?;
        check.document("storageEngine")?;
        check.document("timeseries")?;
        check.string("validationAction")?;
        check.string("validationLevel")?;
        check.document("validator")?;
        check.string("viewOn")?;
        check.write_concern()?;
        let mut options = options.clone();
        unset_default_write_concern(&mut options);
        if let Some(pipeline) = option(&options, "pipeline")
            && !is_pipeline(pipeline, true)?
        {
            return Err(exception::invalid_argument(
                "\"pipeline\" option is not a valid aggregation pipeline",
            ));
        }
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            options,
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<(), Thrown> {
        let mut command =
            PhpArray::from_iter([("create", Value::from(self.collection_name.as_str()))]);
        for (key, value) in &pick(
            &self.options,
            &[
                "capped",
                "comment",
                "expireAfterSeconds",
                "max",
                "maxTimeMS",
                "pipeline",
                "size",
                "validationAction",
                "validationLevel",
                "viewOn",
            ],
        ) {
            command.insert(key.clone(), value.clone());
        }
        for name in [
            "changeStreamPreAndPostImages",
            "clusteredIndex",
            "collation",
            "encryptedFields",
            "indexOptionDefaults",
            "storageEngine",
            "timeseries",
            "validator",
        ] {
            if let Some(value) = option(&self.options, name) {
                command.insert(name, to_object(value));
            }
        }
        run_command(
            manager,
            &self.database_name,
            command,
            &write_execute_options(&self.options),
        )
        .map(drop)
    }
}
