//! The classes a type map may name: PHP classes that implement
//! `MongoDB\BSON\Unserializable`, which a Rust port registers with a
//! factory that makes an empty instance (as the extension instantiates the
//! class without calling its constructor) before `bsonUnserialize()`.
//!
//! Upstream: none

use std::collections::HashMap;
#[expect(
    clippy::disallowed_types,
    reason = "a factory is shared between the registry and the type maps that name it"
)]
use std::sync::Arc;
use std::sync::{LazyLock, RwLock};

use php2rs_compatibility_tools::value::Object;

/// Makes an instance of a registered class, without its constructor.
#[expect(
    clippy::disallowed_types,
    reason = "a factory is shared between the registry and the type maps that name it"
)]
pub type UnserializableFactory = Arc<dyn Fn() -> Object + Send + Sync>;

/// Lowercase class name -> (class name, factory).
static CLASSES: LazyLock<RwLock<HashMap<String, (String, UnserializableFactory)>>> =
    LazyLock::new(RwLock::default);

/// Registers `class` (which must implement `MongoDB\BSON\Unserializable`)
/// for type maps and `__pclass`.
pub fn register_class(class: &str, factory: UnserializableFactory) {
    if let Ok(mut classes) = CLASSES.write() {
        classes.insert(class.to_ascii_lowercase(), (class.to_owned(), factory));
    }
}

/// The registered class named `class` (without case): its name as
/// declared and its factory.
pub fn registered_class(class: &str) -> Option<(String, UnserializableFactory)> {
    let class = class.trim_start_matches('\\').to_ascii_lowercase();
    CLASSES.read().ok()?.get(&class).cloned()
}
