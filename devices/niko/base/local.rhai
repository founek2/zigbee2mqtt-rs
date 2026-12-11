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
