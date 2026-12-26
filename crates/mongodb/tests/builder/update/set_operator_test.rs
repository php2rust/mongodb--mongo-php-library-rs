//! Upstream: mongodb/mongodb tests/Builder/Update/SetOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Update, update};

use crate::builder::support::{assert_same_update, object};

#[test]
fn testSetTopLevelFields() -> Result<(), Thrown> {
    let update = update::set(php_array![
        "quantity" => 500,
        "details" => object(php_array!["model" => "2600", "make" => "Fashionaires"]),
        "tags" => php_array!["coats", "outerwear", "clothing"],
    ])?;
    assert_same_update("update", "SetSetTopLevelFields", &update)
}

#[test]
fn testSetTopLevelFieldsInMultipleCalls() -> Result<(), Thrown> {
    let update = Update::new(php_array![
        update::set(php_array!["quantity" => 500])?,
        update::set(php_array![
            "details" => object(php_array!["model" => "2600", "make" => "Fashionaires"]),
            "tags" => php_array!["coats", "outerwear", "clothing"],
        ])?,
    ])?;
    assert_same_update("update", "SetSetTopLevelFields", &update)
}
