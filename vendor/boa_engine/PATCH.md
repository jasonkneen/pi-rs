# Local patches to boa_engine 0.22.0

## Self-replacing getter inline cache

`get_by_name` previously paired the slot returned by `__get__` with the object's shape after the getter ran. A getter that replaces itself with a data property changes that shape. The next cached read then treats the data value as a callable getter.

Capture the lookup shape before `__get__` and only cache the slot if the shape has not changed. This fixes Zod's memoized shape getters, including those bundled in the Claude Agent SDK.

Regression coverage: `crates/pi-jsrt/tests/boa_patches.rs::self_replacing_getter_does_not_poison_property_cache`.

## Array length fast path must not skip truncation

`Array::set_length` wrote the `length` slot directly for arrays with the template shape. That is only valid when the array does not shrink: `ArraySetLength` must delete the elements past the new length. `splice` reaches this with a smaller length when a coercion grew the array, as in `values.splice({ valueOf() { values.push(4); return 1; } }, 1, 9)`, which left index 3 behind. The fast path now runs only when the new length is at least the current one.

Regression coverage: `crates/pi-jsrt/tests/boa_patches.rs::splice_truncates_elements_added_by_a_coercion`.

## `for (let …)` with all-local bindings allocated a dead persistent register

For a `for (let …)` loop whose bindings are all local, the compiler still called `insert_binding` for the per-iteration copy, which is only emitted for runtime scopes. That allocated a second persistent register for each binding, never written. It kept whatever temporary last used it (for example the argument of `new WeakRef(a.b)`) reachable for the rest of the frame, so a value could not be collected while an async frame was suspended after the loop. The per-iteration indices are now only collected when the loop has a runtime scope.

Regression coverage: `crates/pi-jsrt/tests/boa_patches.rs::for_let_loop_does_not_keep_a_dead_temporary_alive_across_await`.
