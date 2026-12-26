//! Upstream: mongodb/mongodb tests/Builder/Update/RenameOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::update;

use crate::builder::support::assert_same_update;

#[test]
fn testRenameAField() -> Result<(), Thrown> {
    let update = update::rename(php_array!["nmae" => "name"])?;
    assert_same_update("update", "RenameRenameAField", &update)
}

#[test]
fn testRenameAFieldInAnEmbeddedDocument() -> Result<(), Thrown> {
    let update = update::rename(php_array!["name.first" => "name.fname"])?;
    assert_same_update("update", "RenameRenameAFieldInAnEmbeddedDocument", &update)
}

#[test]
fn testRenameAFieldThatDoesNotExist() -> Result<(), Thrown> {
    let update = update::rename(php_array!["wife" => "spouse"])?;
    assert_same_update("update", "RenameRenameAFieldThatDoesNotExist", &update)
}

#[test]
fn testRenameMultipleFields() -> Result<(), Thrown> {
    let update = update::rename(php_array!["nickname" => "alias", "cell" => "mobile"])?;
    assert_same_update("update", "RenameRenameMultipleFields", &update)
}
