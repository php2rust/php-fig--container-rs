//! An unofficial Rust port of
//! [psr/container](https://github.com/php-fig/container) 2.0.2: the PSR-11
//! container interface as a Rust trait.
//!
//! ```
//! use php2rs_compatibility_tools::value::Value;
//! use php2rs_php_fig_container::{ContainerInterface, Throwable};
//!
//! struct Settings;
//!
//! impl ContainerInterface for Settings {
//!     fn get(&self, id: &[u8]) -> Result<Value, Throwable> {
//!         match id {
//!             b"locale" => Ok(Value::from("en")),
//!             _ => Err(Throwable::from(Box::from("No such entry."))),
//!         }
//!     }
//!
//!     fn has(&self, id: &[u8]) -> bool {
//!         id == b"locale"
//!     }
//! }
//!
//! assert!(Settings.has(b"locale"));
//! assert_eq!(Settings.get(b"locale")?, Value::from("en"));
//! assert!(Settings.get(b"theme").is_err());
//! # Ok::<(), Throwable>(())
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/php-fig--container-rs/blob/main/docs/differences.md
//!
//! An identifier is a PHP string (bytes); an entry is any PHP value
//! (`mixed`), a [`Value`]. The two exception interfaces have no
//! methods beyond `\Throwable`'s: an error a container returns is any
//! shared Rust error, and an implementation reports which of the two
//! interfaces it implements through [`CONTAINER_EXCEPTION_INTERFACE`] and
//! [`NOT_FOUND_EXCEPTION_INTERFACE`] in its own `instanceof` answer.
//!
//! psr/container copyright (c) 2013-2016 container-interop, (c) 2016 PHP
//! Framework Interoperability Group; MIT.
//!
//! Upstream: psr/container src/ContainerInterface.php src/ContainerExceptionInterface.php src/NotFoundExceptionInterface.php

#![forbid(unsafe_code)]

use std::error::Error;
use std::sync;

use php2rs_compatibility_tools::value::Value;

/// `Psr\Container\ContainerInterface`.
pub const CONTAINER_INTERFACE: &str = "Psr\\Container\\ContainerInterface";

/// `Psr\Container\ContainerExceptionInterface`, a `\Throwable`: any error
/// while retrieving an entry.
pub const CONTAINER_EXCEPTION_INTERFACE: &str = "Psr\\Container\\ContainerExceptionInterface";

/// `Psr\Container\NotFoundExceptionInterface`, a
/// `ContainerExceptionInterface`: no entry was found.
pub const NOT_FOUND_EXCEPTION_INTERFACE: &str = "Psr\\Container\\NotFoundExceptionInterface";

/// A thrown `\Throwable`, shared as a PHP exception object is.
#[expect(
    clippy::disallowed_types,
    reason = "a thrown PHP exception object is shared by every holder of it"
)]
pub type Throwable = sync::Arc<dyn Error + Send + Sync + 'static>;

/// `ContainerInterface`: a container that exposes its entries.
pub trait ContainerInterface: Send + Sync {
    /// `get($id)`: the entry for the identifier. Errs with a
    /// `NotFoundExceptionInterface` when there is none, or a
    /// `ContainerExceptionInterface` when retrieving it fails.
    fn get(&self, id: &[u8]) -> Result<Value, Throwable>;

    /// `has($id)`: whether `get($id)` would find an entry. `true` does not
    /// promise that `get($id)` succeeds.
    fn has(&self, id: &[u8]) -> bool;
}
