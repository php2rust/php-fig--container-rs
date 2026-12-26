# Differences from PHP

This is the list of the known differences between `php2rs-php-fig-container` and `psr/container` 2.0.2.
Each one has its reason, and the test that fixes the behaviour of the port.
"Types" in the last column means that the compiler enforces it.

Review: the list was made from the source, the notes and the tests of the port on
2026-12-26. It waits for the approval of the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `ContainerExceptionInterface` and `NotFoundExceptionInterface` are interfaces that an exception class implements. | They are constants with the names. A container returns any shared Rust error, and the error itself says which interface it has. | The interfaces add no method to `\Throwable`. | `main.rs::a_missing_entry_is_a_not_found_exception`, `main.rs::a_failing_entry_is_a_container_exception` |
| 2 | An implementation can run on one thread only. | `ContainerInterface` needs `Send + Sync`. | A Rust web server uses the same container on more than one thread. | Types |
