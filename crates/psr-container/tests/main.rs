//! The one test binary: an in-memory container written against the trait,
//! to check that it can be implemented and used as PSR-11 describes. The
//! package has no PHPUnit tests upstream.
//!
//! Upstream: none

use std::collections::HashMap;
use std::error::Error;
use std::fmt;

use php2rs_compatibility_tools::value::Value;
use php2rs_php_fig_container::{
    CONTAINER_EXCEPTION_INTERFACE, ContainerInterface, NOT_FOUND_EXCEPTION_INTERFACE, Throwable,
};

/// An exception of this container, with the PSR-11 interfaces of its class.
#[derive(Debug)]
struct Exception {
    message: String,
    interfaces: &'static [&'static str],
}

impl Exception {
    fn instance_of(&self, class: &str) -> bool {
        self.interfaces.contains(&class)
    }
}

impl fmt::Display for Exception {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for Exception {}

/// What the container holds under an identifier.
enum Entry {
    Value(Value),
    Fails,
}

struct Container(HashMap<&'static [u8], Entry>);

impl ContainerInterface for Container {
    fn get(&self, id: &[u8]) -> Result<Value, Throwable> {
        let name = String::from_utf8_lossy(id);
        let (message, interfaces): (_, &[&str]) = match self.0.get(id) {
            Some(Entry::Value(value)) => return Ok(value.clone()),
            Some(Entry::Fails) => (
                format!("Entry \"{name}\" cannot be built"),
                &[CONTAINER_EXCEPTION_INTERFACE],
            ),
            None => (
                format!("No entry \"{name}\""),
                &[NOT_FOUND_EXCEPTION_INTERFACE, CONTAINER_EXCEPTION_INTERFACE],
            ),
        };
        let exception = Exception {
            message,
            interfaces,
        };
        Err(Throwable::from(Box::<dyn Error + Send + Sync>::from(
            exception,
        )))
    }

    fn has(&self, id: &[u8]) -> bool {
        self.0.contains_key(id)
    }
}

fn container() -> Box<dyn ContainerInterface> {
    Box::new(Container(HashMap::from([
        (b"answer".as_slice(), Entry::Value(Value::Int(42))),
        (b"empty".as_slice(), Entry::Value(Value::Null)),
        (b"broken\xFF".as_slice(), Entry::Fails),
    ])))
}

/// The error of `get($id)`: its text, and whether it is a
/// `NotFoundExceptionInterface` and a `ContainerExceptionInterface`.
fn failure(id: &[u8]) -> Option<(String, bool, bool)> {
    let error = container().get(id).err()?;
    let exception = error.downcast_ref::<Exception>()?;
    Some((
        error.to_string(),
        exception.instance_of(NOT_FOUND_EXCEPTION_INTERFACE),
        exception.instance_of(CONTAINER_EXCEPTION_INTERFACE),
    ))
}

#[test]
fn get_returns_any_value() {
    assert_eq!(Some(Value::Int(42)), container().get(b"answer").ok());
    assert_eq!(Some(Value::Null), container().get(b"empty").ok());
}

#[test]
fn a_missing_entry_is_a_not_found_exception() {
    assert!(!container().has(b"missing"));
    assert_eq!(
        Some(("No entry \"missing\"".to_owned(), true, true)),
        failure(b"missing")
    );
}

/// `has()` does not promise that `get()` succeeds; an identifier is bytes.
#[test]
fn a_failing_entry_is_a_container_exception() {
    assert!(container().has(b"broken\xFF"));
    let (_, not_found, container_exception) = failure(b"broken\xFF").unwrap_or_default();
    assert_eq!((false, true), (not_found, container_exception));
}
