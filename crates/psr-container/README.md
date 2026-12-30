<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# PSR-11 container interface

A port of `psr/container` 2.0.2 (`c71ecc56`), as
installed by symfony/demo. MIT; psr/container copyright container-interop
and PHP Framework Interoperability Group. Unofficial.

| Contract | Source | Evidence |
|---|---|---|
| `ContainerInterface::get(id)` returns an entry (a php-value `Value`) or an error; `has(id)` says whether there is one | `ContainerInterface.php` | `tests/main.rs` implements it |
| The names of `ContainerExceptionInterface` and `NotFoundExceptionInterface`, for implementations' `instanceof` | `ContainerExceptionInterface.php`, `NotFoundExceptionInterface.php` | Constants only |

The package has no PHPUnit tests upstream (`parity/psr/container.tsv` is
empty). Identifiers are PHP strings (bytes). The exception interfaces add
nothing to `\Throwable`, so there is no Rust type for them: a container
returns any shared error, and says through its own `instanceof` answer
which interface that error implements.
