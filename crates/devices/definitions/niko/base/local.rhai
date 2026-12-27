// Niko's configuration cluster (niko.ts local converters of manuSpecificNikoConfig)

// the outlet's child lock and LED (170-33505/170-34605)
fn fz_outlet_config() {
    #{ cluster: "manuSpecificNikoConfig", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let state = #{};
           if msg.data.outletChildLock != () { state.child_lock = if msg.data.outletChildLock == 0 { "LOCK" } else { "UNLOCK" }; }
           if msg.data.ledEnable != () { state.led_enable = msg.data.ledEnable == 1; }
           state
       } }
}

fn tz_outlet_child_lock() {
    #{ key: ["child_lock"],
       convert_set: |key, value, meta| {
           assert_string(value, key);
           let lock = value.to_lower() == "lock";
           #{ actions: [zcl::write("manuSpecificNikoConfig", "outletChildLock", "uint8", if lock { 0 } else { 1 })],
              state: #{ child_lock: if lock { "LOCK" } else { "UNLOCK" } } }
       },
       convert_get: |key, meta| [zcl::read("manuSpecificNikoConfig", ["outletChildLock"])] }
}

// `led_enable`; the switches read the LED color after it
fn tz_led_enable(read_color) {
    #{ key: ["led_enable"],
       convert_set: |key, value, meta| {
           let actions = [zcl::write("manuSpecificNikoConfig", "ledEnable", "uint8", if js_truthy(value) { 1 } else { 0 })];
           if read_color { actions.push(zcl::read("manuSpecificNikoConfig", ["outletLedColor"])); }
           #{ actions: actions, state: #{ led_enable: js_truthy(value) } }
       },
       convert_get: |key, meta| [zcl::read("manuSpecificNikoConfig", ["ledEnable"])] }
}

// the switches' LED enable, color, state and sync mode (per l1 / l2 on a multi endpoint device).
// The LED state and sync mode read `model.meta.multiEndpoint`: a definition without `meta`
// (`has_meta` false) throws herdsman's TypeError there, so nothing is published.
fn fz_switch_config(has_meta) {
    #{ cluster: "manuSpecificNikoConfig", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           if !has_meta && (msg.data.ledState != () || msg.data.ledSyncMode != ()) {
               throw "Cannot read properties of undefined (reading 'multiEndpoint')";
           }
           let state = #{};
           if msg.data.ledEnable != () { state.led_enable = msg.data.ledEnable == 1; }
           if msg.data.outletLedColor != () {
               state.led_color = get_from_lookup(msg.data.outletLedColor,
                   [["0", "OFF"], ["255", "ON"], ["65280", "Blue"], ["16711680", "Red"], ["16777215", "Purple"]]);
           }
           let states = [["0", "OFF"], ["1", "ON"]];
           if msg.data.ledState != () {
               if meta.multi_endpoint == true {
                   for ep in [["l1", 0], ["l2", 1]] {
                       state[`led_state_${ep[0]}`] = get_from_lookup((msg.data.ledState >> ep[1]) & 1, states);
                   }
               } else {
                   state.led_state = get_from_lookup(msg.data.ledState, states);
               }
           }
           let syncs = [["0", "Off"], ["1", "On"], ["2", "Inverted"]];
           if msg.data.ledSyncMode != () {
               if meta.multi_endpoint == true {
                   for ep in [["l1", 0], ["l2", 1]] {
                       let shift = ep[1] * 4;
                       state[`led_sync_mode_${ep[0]}`] = get_from_lookup((msg.data.ledSyncMode & (0xf << shift)) >> shift, syncs);
                   }
               } else {
                   state.led_sync_mode = get_from_lookup(msg.data.ledSyncMode, syncs);
               }
           }
           state
       } }
}

fn tz_led_color() {
    #{ key: ["led_color"],
       convert_set: |key, value, meta| {
           let color = switch value { "OFF" => 0x00, "ON" => 0x0000ff, "Blue" => 0x00ff00, "Red" => 0xff0000, "Purple" => 0xffffff };
           if color == () { throw `led_color was called with an invalid value (${js_string(value)})`; }
           #{ actions: [zcl::write("manuSpecificNikoConfig", "outletLedColor", "uint24", color)], state: #{ led_color: value } }
       },
       convert_get: |key, meta| [zcl::read("manuSpecificNikoConfig", ["outletLedColor"])] }
}

// the connectable switches (552-721X1 / 552-721X2): operation mode and button actions

fn fz_switch_operation_mode() {
    #{ cluster: "manuSpecificNikoConfig", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let state = #{};
           if msg.data.switchOperationMode != () {
               state.operation_mode = get_from_lookup(msg.data.switchOperationMode,
                   [["2", "control_relay"], ["1", "decoupled"], ["0", "unknown"]]);
           }
           state
       } }
}

// local.fz.switch_action: publishes each action of the message. It never returns its state, so
// `action_reporting` isn't published from a report. A single press reports 16 then 64, a hold /
// release cycle 16, 32 and 48 (https://github.com/Koenkk/zigbee2mqtt/issues/13737#issuecomment-1520002786).
fn switch_action_responder(single) {
    #{ cluster: "manuSpecificNikoState", types: ["attributeReport", "readResponse"],
       respond: |msg, meta| {
           let value = msg.data.switchAction;
           if value == () { return []; }
           let buttons = if single { [["", 4], ["ext", 8]] } else { [["left", 4], ["left_ext", 8], ["right", 12], ["right_ext", 16]] };
           let steps = [];
           for button in buttons {
               let shifted = (js_int(value) >> button[1]) & 0xf;
               for action in [["single", 4], ["hold", 2], ["release", 3]] {
                   if shifted == action[1] {
                       let postfix = if button[0] == "" { "" } else { `_${button[0]}` };
                       steps.push(zcl::publish_before(#{ action: action[0] + postfix }));
                   }
               }
           }
           steps
       } }
}

// `enforce_endpoint`: herdsman's `meta.multiEndpointEnforce.operation_mode` (the write goes to
// that endpoint), `()` without one
fn tz_switch_operation_mode(enforce_endpoint) {
    #{ key: ["operation_mode"],
       convert_set: |key, value, meta| {
           // WARN: writing 0x00 seems to brick the device: it needs to be rejoined
           if meta.is_group { throw "Not an endpoint"; }
           let mode = switch value { "control_relay" => 0x02, "decoupled" => 0x01 };
           if mode == () { throw `operation_mode was called with an invalid value (${js_text(value)})`; }
           let opts = if enforce_endpoint == () { #{} } else { #{ endpoint: enforce_endpoint } };
           #{ actions: [zcl::write("manuSpecificNikoConfig", [["switchOperationMode", mode]], opts)], state: #{ operation_mode: value.to_lower() } }
       },
       convert_get: |key, meta| {
           if meta.is_group { throw "Not an endpoint"; }
           let opts = if enforce_endpoint == () { #{} } else { #{ endpoint: enforce_endpoint } };
           [zcl::read("manuSpecificNikoConfig", ["switchOperationMode"], opts)]
       } }
}

// Bit 0: unknown, but set in a reset device (left as it is); bits 1 to 4: reporting of the
// channel 1 button, its external input, the channel 2 button and its external input
fn tz_switch_action_reporting() {
    #{ key: ["action_reporting"],
       convert_set: |key, value, meta| {
           let reporting = switch js_text(value) { "false" => 0x01, "true" => 0x1f };
           if reporting == () { throw `action_reporting was called with an invalid value (${js_text(value)})`; }
           #{ actions: [zcl::write("manuSpecificNikoState", [["switchActionReporting", reporting]])], state: #{ action_reporting: value } }
       },
       convert_get: |key, meta| [zcl::read("manuSpecificNikoState", ["switchActionReporting"])] }
}

// The LED state or sync mode of all endpoints in one value: the endpoint's at its offset (`shift`
// bits per endpoint), the others' from the state (the new value when they have none)
fn led_bits(key, value, meta, lookup, shift) {
    let offsets = [["l1", 0], ["l2", 1]];
    let own = lookup[js_text(value)];
    if offsets.all(|o| o[0] != meta.endpoint_name) { return own; }
    let result = 0;
    for o in offsets {
        let state = if o[0] == meta.endpoint_name { value } else { meta.state[`${key}_${o[0]}`] };
        let bits = lookup[js_text(state)] ?? own;
        result = result | (bits << (o[1] * shift));
    }
    result
}

fn tz_switch_led_state() {
    #{ key: ["led_state"],
       convert_set: |key, value, meta| {
           let lookup = #{ "OFF": 0, "ON": 1 };
           if lookup[js_text(value)] == () { throw `led_state was called with an invalid value (${js_text(value)})`; }
           let bits = led_bits(key, value, meta, lookup, 1);
           #{ actions: [zcl::write("manuSpecificNikoConfig", [["ledState", bits]])], state: #{ led_state: value } }
       },
       convert_get: |key, meta| [zcl::read("manuSpecificNikoConfig", ["ledState"])] }
}

fn tz_switch_led_sync_mode() {
    #{ key: ["led_sync_mode"],
       convert_set: |key, value, meta| {
           let lookup = #{ "Off": 0, "On": 1, "Inverted": 2 };
           if lookup[js_text(value)] == () { throw `led_sync_mode was called with an invalid value (${js_text(value)})`; }
           let bits = led_bits(key, value, meta, lookup, 4);
           #{ actions: [zcl::write("manuSpecificNikoConfig", [["ledSyncMode", bits]])], state: #{ led_sync_mode: value } }
       },
       convert_get: |key, meta| [zcl::read("manuSpecificNikoConfig", ["ledSyncMode"])] }
}
