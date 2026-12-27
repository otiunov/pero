//! Helpers shared by the test modules of this task.

use std::fmt::Debug;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use pero_contracts::{Duration, Timestamp};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// `ts("…")` of the test cases: the timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// `T0` of the test cases.
pub fn t0() -> Timestamp {
    ts("2026-12-25T03:00:00Z")
}

pub fn secs(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

/// The timestamp `seconds` after `start`.
pub fn after(start: Timestamp, seconds: u64) -> Timestamp {
    start.checked_add(secs(seconds)).unwrap()
}

/// The timestamp `seconds` before `start`.
pub fn before(start: Timestamp, seconds: u64) -> Timestamp {
    start.checked_sub(secs(seconds)).unwrap()
}

/// A waker that counts its wake-ups.
pub struct WakeCounter(AtomicUsize);

impl WakeCounter {
    pub fn new() -> Arc<WakeCounter> {
        Arc::new(WakeCounter(AtomicUsize::new(0)))
    }

    pub fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

impl Wake for WakeCounter {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// One call of `poll`, with a waker that reports to `counter`.
pub fn poll_once<F>(future: Pin<&mut F>, counter: &Arc<WakeCounter>) -> Poll<F::Output>
where
    F: Future + ?Sized,
{
    let waker = Waker::from(Arc::clone(counter));
    let mut context = Context::from_waker(&waker);
    future.poll(&mut context)
}

/// The message of the error that reading `json` as a `T` gives.
pub fn json_error<T>(json: &str) -> String
where
    T: DeserializeOwned + Debug,
{
    match serde_json::from_str::<T>(json) {
        Ok(value) => panic!("{json} was read as {value:?}, expected an error"),
        Err(error) => error.to_string(),
    }
}

/// The message of the error that reading `yaml` as a `T` gives.
pub fn yaml_error<T>(yaml: &str) -> String
where
    T: DeserializeOwned + Debug,
{
    match serde_saphyr::from_str::<T>(yaml) {
        Ok(value) => panic!("{yaml:?} was read as {value:?}, expected an error"),
        Err(error) => error.to_string(),
    }
}

/// The root of the schema that `schemars::schema_for!(T)` gives, without `$schema`.
pub fn schema_root<T: JsonSchema>() -> Map<String, Value> {
    let schema = schemars::schema_for!(T);
    match serde_json::to_value(&schema).unwrap() {
        Value::Object(mut root) => {
            root.remove("$schema");
            root
        }
        other => panic!("the schema is not an object: {other}"),
    }
}

/// The keywords of a schema object, sorted.
pub fn keywords(schema: &Map<String, Value>) -> Vec<&str> {
    let mut keys: Vec<&str> = schema.keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

/// The pattern of a timestamp in a schema (specification, G5).
pub const TIMESTAMP_PATTERN: &str =
    r"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]{3})?Z$";

/// The root of the workspace: two folders up from the acceptance crate.
pub fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}
