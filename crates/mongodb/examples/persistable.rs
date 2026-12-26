//! Objects that become documents, and documents that become objects of the
//! same class.
//!
//! Upstream: mongodb/mongodb examples/persistable.php

use std::env;
#[expect(clippy::disallowed_types, reason = "a factory is shared")]
use std::sync::Arc;
use std::sync::Mutex;

use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::{
    Key, PhpArray, PhpObject, Thrown, Value, ops, php_array, value,
};
use php2rs_mongodb_mongodb::Client;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::{
    ObjectId, PERSISTABLE, SERIALIZABLE, UNSERIALIZABLE, register_class,
};

/// `bsonSerialize()` and `bsonUnserialize()` of the two classes: the fields
/// of the document are the properties of the object.
#[derive(Debug)]
struct Persistable {
    class: &'static str,
    fields: Mutex<PhpArray>,
}

impl Persistable {
    const ENTRY: &'static str = "MongoDB\\Examples\\Persistable\\PersistableEntry";
    const EMAIL: &'static str = "MongoDB\\Examples\\Persistable\\PersistableEmail";

    const fn new(class: &'static str, fields: PhpArray) -> Self {
        Self {
            class,
            fields: Mutex::new(fields),
        }
    }

    fn entry(name: &str, emails: impl IntoIterator<Item = Self>) -> Result<Self, Thrown> {
        let emails = PhpArray::list(emails.into_iter().map(Value::new_object));
        let id = ObjectId::generate().object();
        let fields = php_array!["_id" => id, "name" => name, "emails" => emails];
        Ok(Self::new(Self::ENTRY, fields))
    }

    fn email(kind: &str, address: &str) -> Self {
        Self::new(
            Self::EMAIL,
            php_array!["type" => kind, "address" => address],
        )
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

impl PhpObject for Persistable {
    fn class(&self) -> &str {
        self.class
    }

    fn properties(&self) -> PhpArray {
        self.fields()
    }

    fn instance_of(&self, class: &str) -> bool {
        [PERSISTABLE, SERIALIZABLE, UNSERIALIZABLE].contains(&class)
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name {
            "bsonSerialize" => Some(Ok(Value::Array(self.fields()))),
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
    for class in [Persistable::ENTRY, Persistable::EMAIL] {
        let factory = move || value::new_object(Persistable::new(class, PhpArray::new()));
        register_class(class, Arc::new(factory));
    }
    let none = PhpArray::new();
    let uri = env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://127.0.0.1/".to_owned());
    let client = Client::new(Some(&uri), &none, &none)?;
    let collection = client.get_collection("test", "persistable", &none)?;
    collection.drop(&none)?;

    let entry = Persistable::entry(
        "alcaeus",
        [
            Persistable::email("work", "alcaeus@example.com"),
            Persistable::email("private", "secret@example.com"),
        ],
    )?;
    collection.insert_one(&Value::new_object(entry), &none)?;

    let found = collection.find_one(&none.clone().into(), &none)?;
    let Some(entry) = found
        .as_object()
        .and_then(|entry| entry.downcast_ref::<Persistable>())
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
            .and_then(|email| email.downcast_ref::<Persistable>())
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
