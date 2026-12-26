//! Documents that become objects of the classes that a type map names.
//!
//! Upstream: mongodb/mongodb examples/typemap.php

use std::env;
#[expect(clippy::disallowed_types, reason = "a factory is shared")]
use std::sync::Arc;
use std::sync::Mutex;

use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::{
    Key, PhpArray, PhpObject, Thrown, Value, ops, php_array, value,
};
use php2rs_mongodb_mongodb::Client;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::{UNSERIALIZABLE, register_class};

/// `bsonUnserialize()` of the two classes: the fields
/// of the document are the properties of the object.
#[derive(Debug)]
struct Unserializable {
    class: &'static str,
    fields: Mutex<PhpArray>,
}

impl Unserializable {
    const ENTRY: &'static str = "MongoDB\\Examples\\Typemap\\TypeMapEntry";
    const EMAIL: &'static str = "MongoDB\\Examples\\Typemap\\TypeMapEmail";

    const fn new(class: &'static str, fields: PhpArray) -> Self {
        Self {
            class,
            fields: Mutex::new(fields),
        }
    }

    fn fields(&self) -> PhpArray {
        let fields = self.fields.lock();
        fields.unwrap_or_else(|error| error.into_inner()).clone()
    }

    /// The field `name` as text.
    fn text(&self, name: &str) -> Result<String, Thrown> {
        let text = ops::to_string(self.fields().get(&Key::from(name)).unwrap_or(&Value::Null))?;
        Ok(text.to_string_lossy().into_owned())
    }
}

impl PhpObject for Unserializable {
    fn class(&self) -> &str {
        self.class
    }

    fn properties(&self) -> PhpArray {
        self.fields()
    }

    fn instance_of(&self, class: &str) -> bool {
        class == UNSERIALIZABLE
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name {
            "bsonUnserialize" => {
                if let (Ok(mut fields), Some(data)) = (self.fields.lock(), arguments.first()) {
                    *fields = to_array(data);
                }
                Some(Ok(Value::Null))
            }
            _ => None,
        }
    }
}

/// Runs the example. `print` gets each line of the output.
#[expect(clippy::disallowed_types, reason = "a factory is shared")]
pub fn run(print: fn(&str)) -> Result<(), Thrown> {
    for class in [Unserializable::ENTRY, Unserializable::EMAIL] {
        let factory = move || value::new_object(Unserializable::new(class, PhpArray::new()));
        register_class(class, Arc::new(factory));
    }
    let none = PhpArray::new();
    let uri = env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://127.0.0.1/".to_owned());
    let client = Client::new(Some(&uri), &none, &none)?;
    let collection = client.get_collection("test", "typemap", &none)?;
    collection.drop(&none)?;

    let email =
        |kind: &str, address: &str| Value::Array(php_array!["type" => kind, "address" => address]);
    let emails = PhpArray::list([
        email("work", "alcaeus@example.com"),
        email("private", "secret@example.com"),
    ]);
    let document = php_array!["name" => "alcaeus", "emails" => emails];
    collection.insert_one(&document.into(), &none)?;

    let field_paths = php_array![
        // The field is an array, and each element an object of the class.
        "emails" => "array",
        "emails.$" => Unserializable::EMAIL,
    ];
    let type_map = php_array!["root" => Unserializable::ENTRY, "fieldPaths" => field_paths];
    let options = php_array!["typeMap" => type_map];
    let found = collection.find_one(&none.into(), &options)?;
    let Some(entry) = found
        .as_object()
        .and_then(|entry| entry.downcast_ref::<Unserializable>())
    else {
        return Ok(());
    };
    print(&format!(
        "{} {}: {}",
        entry.class,
        entry.text("_id")?,
        entry.text("name")?
    ));
    let fields = entry.fields();
    let emails = fields.get(&Key::from("emails")).unwrap_or(&Value::Null);
    for email in to_array(emails).values() {
        if let Some(email) = email
            .as_object()
            .and_then(|email| email.downcast_ref::<Unserializable>())
        {
            let (kind, address) = (email.text("type")?, email.text("address")?);
            print(&format!("{} {kind}: {address}", email.class));
        }
    }
    Ok(())
}

#[expect(clippy::print_stdout, reason = "the example shows its output")]
fn main() -> Result<(), Thrown> {
    run(|line| println!("{line}"))
}
