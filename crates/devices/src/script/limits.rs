//! What a script may use: sizes of its values, time per call, no blocking. Scripts arrive
//! through `bridge/request/converter/save` and run on the runtime's only thread, so a script
//! that allocates without bound, nests values without bound or blocks would stop the process.

use std::cell::Cell;
use std::time::{Duration, Instant};

use rhai::{Dynamic, Engine, INT};

use super::RhaiResult;
use super::convert::err;

/// The longest string a script may build: 1 MiB.
pub(crate) const MAX_STRING: usize = 1 << 20;
/// The most entries an array or a map may hold, nested values counted. A Node `Buffer` is an
/// array of bytes; the largest a definition builds is a Zosung IR code, capped at 0x10000.
pub(crate) const MAX_ENTRIES: usize = 0x10000;
/// The most nested function calls.
const MAX_CALL_LEVELS: usize = 64;
/// The most operations one call runs.
const MAX_OPERATIONS: u64 = 1_000_000;
/// How long one call may run. The operations are counted, but a native function may take long
/// within that count.
const MAX_CALL_TIME: Duration = Duration::from_secs(1);
/// How many operations pass between two checks of the time.
const TIME_CHECK_EVERY: u64 = 1024;

/// Sets the limits on `engine`, routes `print` / `debug` to the log and disables `sleep`.
pub(super) fn apply(engine: &mut Engine) {
    engine.set_max_operations(MAX_OPERATIONS);
    engine.set_max_expr_depths(128, 64);
    engine.set_max_call_levels(MAX_CALL_LEVELS);
    engine.set_max_string_size(MAX_STRING);
    engine.set_max_array_size(MAX_ENTRIES);
    engine.set_max_map_size(MAX_ENTRIES);
    engine.on_progress(progress);
    engine.on_print(|text| tracing::info!("{text}"));
    engine.on_debug(|text, source, pos| match source {
        Some(source) => tracing::debug!("{source} @ {pos:?}: {text}"),
        None => tracing::debug!("{pos:?}: {text}"),
    });
    // Rhai's `sleep` blocks the thread
    engine.register_fn("sleep", |_: INT| -> RhaiResult<()> { no_sleep() });
    engine.register_fn("sleep", |_: f64| -> RhaiResult<()> { no_sleep() });
}

fn no_sleep() -> RhaiResult<()> {
    err("sleep is not available: a script runs on the thread of the whole program")
}

/// A size a script passes to a native function (`buffer::alloc`, `pad_start`, ..), refused
/// when it is negative or larger than `max`: checked before the function allocates it.
pub(crate) fn checked_size(size: INT, max: usize, what: &str) -> RhaiResult<usize> {
    match usize::try_from(size) {
        Ok(n) if n <= max => Ok(n),
        _ => err(format!("{what} {size} is out of range 0..={max}")),
    }
}

thread_local! {
    /// The operations counted at the last check of this thread's call, and when it started.
    static CALL: Cell<(u64, Option<Instant>)> = const { Cell::new((0, None)) };
}

/// Rhai counts the operations of each call from 1. A count below the last one is a new call.
fn progress(operations: u64) -> Option<Dynamic> {
    CALL.with(|call| {
        let (last, start) = call.get();
        let start = match start {
            Some(start) if operations > last => start,
            _ => Instant::now(),
        };
        call.set((operations, Some(start)));
        (operations.is_multiple_of(TIME_CHECK_EVERY) && start.elapsed() > MAX_CALL_TIME)
            .then(|| Dynamic::from(format!("a call ran longer than {MAX_CALL_TIME:?}")))
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::DeviceStore;

    /// Each of these scripts aborted the process (an allocation failure, a capacity overflow, a
    /// stack overflow while dropping) or blocked its thread; each is a script error now.
    #[test]
    fn scripts_that_would_stop_the_process_fail() {
        let (engine, _) = super::super::engine(Arc::new(DeviceStore::default()));
        let scripts = [
            r#"let s = "0123456789abcdef"; for i in 0..40 { s += s; }"#,
            "buffer::alloc(100000000000)",
            "buffer::alloc(9000000000000000000)",
            "buffer::alloc(-1)",
            r#""abc".pad_start(9000000000000, "xy")"#,
            "crypto::random_bytes(100000000000)",
            "let a = []; for i in 0..100000 { a = [take(a)]; } a = ();",
            "sleep(3)",
            "sleep(0.5)",
            "loop {}",
        ];
        for script in scripts {
            let started = std::time::Instant::now();
            let result = engine.run(script);
            assert!(result.is_err(), "{script}");
            assert!(started.elapsed().as_secs() < 3, "{script}");
        }
    }

    /// What definitions build stays within the limits: a Zosung IR code buffer of 0x10000 bytes.
    #[test]
    fn values_of_definitions_fit() {
        let (engine, _) = super::super::engine(Arc::new(DeviceStore::default()));
        let len = engine.eval::<i64>("buffer::alloc(0x10000).len()").unwrap();
        assert_eq!(len, 0x10000);
        let text = engine.eval::<String>(r#""7".pad_start(3, "0")"#).unwrap();
        assert_eq!(text, "007");
    }
}
