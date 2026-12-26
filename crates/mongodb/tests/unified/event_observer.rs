//! `MongoDB\Tests\UnifiedSpecTests\EventObserver`: the command events of a
//! client, compared with the expected events.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/EventObserver.php

use std::cell::RefCell;
use std::sync::Mutex;

use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::monitoring::{
    CommandFailedEvent, CommandStartedEvent, CommandSubscriber, CommandSucceededEvent,
};

use crate::entity_map::EntityMap;
use crate::matches::Matches;
use crate::util::{
    Checked, boolean, check, fail, field, has_only_keys, object, optional, single, string,
};

/// The commands whose documents are always secret.
const SENSITIVE: [&str; 9] = [
    "authenticate",
    "saslStart",
    "saslContinue",
    "getnonce",
    "createUser",
    "updateUser",
    "copydbgetnonce",
    "copydbsaslstart",
    "copydb",
];

/// The commands whose documents are secret when they authenticate.
const SPECULATIVE: [&str; 3] = ["ismaster", "isMaster", "hello"];

/// The events of the test format that PHP does not have.
const UNSUPPORTED: [&str; 11] = [
    "poolCreatedEvent",
    "poolReadyEvent",
    "poolClearedEvent",
    "poolClosedEvent",
    "connectionCreatedEvent",
    "connectionReadyEvent",
    "connectionClosedEvent",
    "connectionCheckOutStartedEvent",
    "connectionCheckOutFailedEvent",
    "connectionCheckedOutEvent",
    "connectionCheckedInEvent",
];

thread_local! {
    /// The client whose operation runs. A subscriber is called in the
    /// thread of the operation.
    static ACTIVE_CLIENT: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// `Context::setActiveClient($clientId)`.
pub fn set_active_client(id: Option<String>) {
    ACTIVE_CLIENT.set(id);
}

#[derive(Debug, Clone)]
enum Event {
    Started(CommandStartedEvent),
    Succeeded(CommandSucceededEvent),
    Failed(CommandFailedEvent),
}

/// Calls an accessor that the three events have.
macro_rules! common {
    ($event:expr, $method:ident) => {
        match $event {
            Event::Started(event) => event.$method(),
            Event::Succeeded(event) => event.$method(),
            Event::Failed(event) => event.$method(),
        }
    };
}

impl Event {
    const fn name(&self) -> &'static str {
        match self {
            Self::Started(_) => "commandStartedEvent",
            Self::Succeeded(_) => "commandSucceededEvent",
            Self::Failed(_) => "commandFailedEvent",
        }
    }

    fn is_sensitive(&self) -> bool {
        let name = common!(self, command_name);
        if SENSITIVE.contains(&name) {
            return true;
        }
        if !SPECULATIVE.contains(&name) {
            return false;
        }
        let document = match self {
            Self::Started(event) => event.command(),
            Self::Succeeded(event) => event.reply(),
            Self::Failed(event) => event.reply(),
        };
        document.is_ok_and(|document| to_array(&document).is_empty())
    }
}

/// The observer of one client.
#[derive(Debug)]
pub struct EventObserver {
    client: String,
    events: Mutex<Vec<Event>>,
    observed: Vec<String>,
    ignored_commands: Vec<String>,
    observes_sensitive_commands: bool,
}

impl EventObserver {
    /// `new EventObserver($observeEvents, $ignoreCommands,
    /// $observeSensitiveCommands, $clientId, $context)`.
    pub fn new(
        client: &str,
        events: Vec<String>,
        mut ignored_commands: Vec<String>,
        observes_sensitive_commands: bool,
    ) -> Checked<Self> {
        check(!events.is_empty(), || "observeEvents is empty".to_owned())?;
        for event in &events {
            let is_known = UNSUPPORTED.contains(&event.as_str())
                || matches!(
                    event.as_str(),
                    "commandStartedEvent" | "commandSucceededEvent" | "commandFailedEvent"
                );
            check(is_known, || format!("Unknown event type: {event}"))?;
        }
        ignored_commands.push("configureFailPoint".to_owned());
        Ok(Self {
            client: client.to_owned(),
            events: Mutex::default(),
            observed: events,
            ignored_commands,
            observes_sensitive_commands,
        })
    }

    fn handle(&self, event: Event) {
        let is_active = ACTIVE_CLIENT.with_borrow(|active| active.as_ref() == Some(&self.client));
        let command = common!(&event, command_name);
        if is_active
            && self.observed.iter().any(|name| name == event.name())
            && !self.ignored_commands.iter().any(|name| name == command)
            && (self.observes_sensitive_commands || !event.is_sensitive())
        {
            self.events.lock().unwrap().push(event);
        }
    }

    fn events(&self) -> Vec<Event> {
        self.events.lock().unwrap().clone()
    }

    /// `getLsidsOnLastTwoCommands()`.
    pub fn lsids_on_last_two_commands(&self) -> Checked<[Value; 2]> {
        let mut lsids = Vec::new();
        for event in self.events().iter().rev() {
            if let Event::Started(event) = event {
                match field(&to_array(&event.command()?), "lsid") {
                    Some(lsid) => lsids.push(lsid),
                    None => return fail("The command has no lsid"),
                }
            }
            if let [last, previous] = lsids.as_slice() {
                return Ok([last.clone(), previous.clone()]);
            }
        }
        fail("Not enough CommandStartedEvents observed")
    }

    /// `assert($expectedEvents, $ignoreExtraEvents)`.
    pub fn check(
        &self,
        expected: &[Value],
        ignore_extra_events: bool,
        entities: &EntityMap,
    ) -> Checked {
        let actual = self.events();
        let has_count = if ignore_extra_events {
            actual.len() >= expected.len()
        } else {
            actual.len() == expected.len()
        };
        check(has_count, || {
            let names: Vec<String> = actual
                .iter()
                .map(|event| format!("{} {}", event.name(), common!(event, command_name)))
                .collect();
            format!(
                "{}: {} events expected, {} events observed: {names:?}",
                self.client,
                expected.len(),
                actual.len()
            )
        })?;
        for (index, (expected, actual)) in expected.iter().zip(&actual).enumerate() {
            let (name, data) = single(&object(expected)?)?;
            let message = format!("{} event[{index}]", self.client);
            check(actual.name() == name, || {
                format!(
                    "{message}: {name} expected, {} {} observed",
                    actual.name(),
                    common!(actual, command_name)
                )
            })?;
            check_event(actual, &object(&data)?, &message, entities)?;
        }
        Ok(())
    }
}

fn check_event(
    actual: &Event,
    expected: &PhpArray,
    message: &str,
    entities: &EntityMap,
) -> Checked {
    let mut keys = vec![
        "commandName",
        "databaseName",
        "hasServiceId",
        "hasServerConnectionId",
    ];
    let document = match actual {
        Event::Started(event) => Some(("command", event.command()?)),
        Event::Succeeded(event) => Some(("reply", event.reply()?)),
        Event::Failed(_) => None,
    };
    if let Some((name, actual)) = document {
        keys.push(name);
        if let Some(expected) = field(expected, name) {
            object(&expected)?;
            Matches::new(&expected, Some(entities))
                .check(&actual, &format!("{message}: {name} matches"))?;
        }
    }
    has_only_keys(expected, &keys)?;
    let texts = [
        ("commandName", common!(actual, command_name)),
        ("databaseName", common!(actual, database_name)),
    ];
    for (name, actual) in texts {
        if let Some(expected) = optional(expected, name, string)? {
            check(expected == actual, || {
                format!("{message}: {name} is {actual}, not {expected}")
            })?;
        }
    }
    let flags = [
        ("hasServiceId", common!(actual, service_id).is_some()),
        (
            "hasServerConnectionId",
            common!(actual, server_connection_id).is_some(),
        ),
    ];
    for (name, actual) in flags {
        if let Some(expected) = optional(expected, name, boolean)? {
            check(expected == actual, || {
                format!("{message}: {name} is {actual}")
            })?;
        }
    }
    Ok(())
}

impl CommandSubscriber for EventObserver {
    fn command_started(&self, event: &CommandStartedEvent) -> Result<(), Thrown> {
        self.handle(Event::Started(event.clone()));
        Ok(())
    }

    fn command_succeeded(&self, event: &CommandSucceededEvent) -> Result<(), Thrown> {
        self.handle(Event::Succeeded(event.clone()));
        Ok(())
    }

    fn command_failed(&self, event: &CommandFailedEvent) -> Result<(), Thrown> {
        self.handle(Event::Failed(event.clone()));
        Ok(())
    }
}
