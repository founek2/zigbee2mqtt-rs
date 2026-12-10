//! somfy.ts `glydeaWindowCovering` (9028412A): the Glydea motor's spurious position 0, dropped
//! when it can't be what the last `/set` asked for.

use serde_json::json;

use super::*;

struct Glydea {
    reg: Registry,
    def: Arc<Definition>,
    dev: DeviceRecord,
}

impl Glydea {
    fn new() -> Self {
        let reg = registry();
        let dev = device("Glydea Ultra Curtain");
        let def = def_of(&reg, &dev, "9028412A");
        Self { reg, def, dev }
    }

    fn set(&self, key: &str, value: Json) -> anyhow::Result<SetResult> {
        set_with(
            &self.reg,
            &self.def,
            &self.dev,
            json!({}),
            json!({ key: value }),
            key,
        )
    }

    fn message(&self, msg_type: &str, data: Json) -> Json {
        convert(
            &self.reg,
            &self.def,
            &self.dev,
            msg("closuresWindowCovering", msg_type, data),
        )
    }

    fn report(&self, data: Json) -> Json {
        self.message("attributeReport", data)
    }
}

fn lift(raw: u8) -> Json {
    json!({ "currentPositionLiftPercentage": raw })
}

const OPEN: fn() -> Json = || json!({"position": 100, "state": "OPEN"});

#[test]
fn a_zero_without_a_request_is_kept() {
    let g = Glydea::new();
    assert_eq!(g.report(lift(0)), OPEN());
}

#[test]
fn a_zero_that_is_not_the_requested_position_is_dropped_once() {
    let g = Glydea::new();
    g.set("position", json!(50)).unwrap();
    assert_eq!(g.report(lift(50)), json!({"position": 50, "state": "OPEN"}));
    assert_eq!(g.report(lift(0)), json!({}));
    // the request is used up: the next zero is real
    assert_eq!(g.report(lift(0)), OPEN());
}

#[test]
fn a_zero_after_open_is_kept_and_after_stop_dropped() {
    let g = Glydea::new();
    g.set("state", json!("OPEN")).unwrap();
    assert_eq!(g.report(lift(0)), OPEN());
    g.set("state", json!("stop")).unwrap();
    assert_eq!(g.report(lift(0)), json!({}));
}

#[test]
fn a_read_is_authoritative() {
    let g = Glydea::new();
    g.set("state", json!("stop")).unwrap();
    assert_eq!(g.message("readResponse", lift(0)), OPEN());
    // and leaves the request for the next report
    assert_eq!(g.report(lift(0)), json!({}));
}

#[test]
fn a_movement_started_on_the_device_forgets_the_request() {
    let g = Glydea::new();
    g.set("position", json!(30)).unwrap();
    assert_eq!(g.report(json!({"windowCoveringType": 0})), json!({}));
    assert_eq!(g.report(json!({"windowCoveringType": 1})), json!({}));
    assert_eq!(g.report(lift(0)), OPEN());
}

/// The request is forgotten when it fails (`catch (error) { clearGlydeaTarget(entity); throw
/// error; }`), so the command is in a `Try` that clears it, then fails with the same error.
#[test]
fn requests_forget_the_target_when_they_fail() {
    let g = Glydea::new();
    let result = g.set("position", json!(40)).unwrap();
    assert_eq!(result.state, data(json!({"position": 40})));
    let [Action::Try { actions, fallback }] = result.actions.as_slice() else {
        panic!("one try: {:?}", result.actions);
    };
    assert_eq!(command_of(&actions[0]).0, "closuresWindowCovering");
    assert_eq!(fallback.len(), 2);
    assert_eq!(fallback[1], Action::rethrow());

    assert_eq!(
        g.set("state", json!("ajar")).unwrap_err().to_string(),
        "Key 'ajar' not found in: [open, close, stop, on, off]"
    );
    assert_eq!(
        g.set("position", json!("x")).unwrap_err().to_string(),
        "'position' is not a number, got string (x)"
    );
    // tilt isn't tracked
    assert!(matches!(
        g.set("tilt", json!(10)).unwrap().actions.as_slice(),
        [Action::Zcl(_)]
    ));
}
