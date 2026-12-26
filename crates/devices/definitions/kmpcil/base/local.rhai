// lib of src/devices/kmpcil.ts: `handleKmpcilPresence`, shared by the KMPCIL converters. Any
// message means presence; `presence: false` follows after the timeout of the power mode (on DC
// `presence_timeout_dc`, 60 s, else `presence_timeout_battery`, 420 s), restarted by each
// message.

fn presence_timeout(meta) {
    let options = meta.options ?? #{};
    let mode = if meta.state != () { meta.state.power_state } else { false };
    let dc = mode != () && mode != false && mode != 0 && mode != "";
    let option = if dc { options.presence_timeout_dc } else { options.presence_timeout_battery };
    let timeout = option ?? if dc { 60 } else { 420 };
    js_number(timeout)
}

// Node's `setTimeout` delay: 1 ms when it is not a number from 1 to 2^31 - 1
fn timeout_ms(ms) { if ms >= 1.0 && ms <= 2147483647.0 { ms.to_int() } else { 1 } }

// The responder of a converter that calls `handleKmpcilPresence`.
fn presence_responder(cluster) {
    #{ cluster: cluster, types: ["attributeReport", "readResponse"],
       respond: |msg, meta| [
           zcl::cancel_timers("presence"),
           zcl::timer("presence", timeout_ms(presence_timeout(meta) * 1000), zcl::publish_state(#{ presence: false })),
       ] }
}

// `kmpcilOptions.presence_timeout_dc()`, `presence_timeout_battery()`
fn presence_options() {
    [
        e::numeric("presence_timeout_dc", access::STATE).with_value_min(60).with_description("Time in seconds after which presence is cleared after detecting it (default 60 seconds) while in DC."),
        e::numeric("presence_timeout_battery", access::STATE).with_value_min(120).with_description("Time in seconds after which presence is cleared after detecting it (default 420 seconds) while in Battery."),
    ]
}
