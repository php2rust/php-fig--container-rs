<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-php-fig-container

An unofficial Rust port of
[psr/container](https://github.com/php-fig/container) 2.0.2: the PSR-11
container interface as a Rust trait.

[Documentation](https://docs.rs/php2rs-php-fig-container) ·
[Source](https://github.com/php2rust/php-fig--container-rs/tree/main/crates/psr-container) ·
[Original PHP package](https://github.com/php-fig/container)

```toml
[dependencies]
php2rs-php-fig-container = "0.1.0"
php2rs-compatibility-tools = "0.1.0"
```

```rust
use php2rs_compatibility_tools::value::Value;
use php2rs_php_fig_container::{ContainerInterface, Throwable};

struct Settings;

impl ContainerInterface for Settings {
    fn get(&self, id: &[u8]) -> Result<Value, Throwable> {
        match id {
            b"locale" => Ok(Value::from("en")),
            _ => Err(Throwable::from(Box::from("No such entry."))),
        }
    }

    fn has(&self, id: &[u8]) -> bool {
        id == b"locale"
    }
}

assert!(Settings.has(b"locale"));
assert_eq!(Settings.get(b"locale")?, Value::from("en"));
assert!(Settings.get(b"theme").is_err());
```

Not affiliated with or endorsed by PHP-FIG (the PHP Framework Interoperability
Group). MIT, as the original: see LICENSE and LICENSE-UPSTREAM for the
licenses and copyright notices.

| Contract | Source | Evidence |
|---|---|---|
| `ContainerInterface::get(id)` returns an entry (a `Value`) or an error; `has(id)` says whether there is one | `ContainerInterface.php` | `tests/main.rs` implements it |
| The names of `ContainerExceptionInterface` and `NotFoundExceptionInterface`, for implementations' `instanceof` | `ContainerExceptionInterface.php`, `NotFoundExceptionInterface.php` | Constants only |

The package has no PHPUnit tests upstream (`parity/psr/container.tsv` is
empty). Identifiers are PHP strings (bytes). The exception interfaces add
nothing to `\Throwable`, so there is no Rust type for them: a container
returns any shared error, and says through its own `instanceof` answer
which interface that error implements.
