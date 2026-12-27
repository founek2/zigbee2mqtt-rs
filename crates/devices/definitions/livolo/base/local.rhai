// Livolo: the converters shared by the TI0001 definitions (`fzLocal`, `tzLocal`, `mLocal` of
// src/devices/livolo.ts). Livolo's devices talk in frames ZCL doesn't define: reports of the
// reserved frame type 2 (`7a d1 ..`, `raw` messages), and writes and read responses with
// reserved bits 3, sequence number 0xe9 and data types herdsman doesn't know.

const MANUFACTURER_CODE = 0x1ad2;

/// herdsman's options of Livolo's writes (`writeUndiv` where `undiv`).
fn frame_options(undiv) {
    let o = #{ manufacturer_code: 0x1ad2, disable_default_response: true, disable_response: true,
               reserved_bits: 3, direction: "server_to_client", tsn: 0xe9 };
    if undiv { o.write_undiv = true; }
    o
}

/// `entity.command("genOnOff", "toggle", {}, {transactionSequenceNumber: 0})`
fn toggle() { zcl::command("genOnOff", "toggle", #{}, #{ tsn: 0 }) }

/// `mLocal.poll()`'s `poll`: a toggle from endpoint 8 to endpoint 6, its failure ignored ("device
/// is lost, need to permit join").
fn poll_actions() {
    [zcl::optional(zcl::command("genOnOff", "toggle", #{}, #{ endpoint: 6, tsn: 0, src_endpoint: 8,
        disable_response: true, disable_recovery: true }))]
}

/// `mLocal.poll()`: `m.poll({key: "interval", defaultIntervalSeconds: 300, poll})` and the poll in
/// configure.
fn poll() {
    extend(#{ poll: #{ interval: 300, actions: poll_actions() }, configure: poll_actions() })
}

/// `msg.data.indexOf(header) === 0`
fn starts_with_bytes(data, header) {
    if data.len() < header.len() { return false; }
    for i in 0..header.len() {
        if data[i] != header[i] { return false; }
    }
    true
}

/// `buf.includes(Buffer.from(needle), from)`
fn includes_bytes(data, needle, from) {
    let last = data.len() - needle.len();
    for start in from..=last {
        let found = true;
        for i in 0..needle.len() {
            if data[start + i] != needle[i] { found = false; break; }
        }
        if found { return true; }
    }
    false
}

/// `status & bit ? "ON" : "OFF"` of a byte that may be past the end (`undefined & 1` is 0).
fn on_off_bit(data, index, bit) { if (data.byte(index) & bit) != 0 { "ON" } else { "OFF" } }

/// The bytes of a raw message (herdsman's `msg.data` Buffer).
fn raw_of(msg) { msg.data.raw }

/// `fzLocal.prevent_disconnect({dp, payload})`: answers the pairing frame `7a d1 .. dp` of
/// datapoint `dp` with a read response on endpoint 6, so the device stays in the network.
/// `payload(data)` gives its attributes (`[[id, type, value]]`).
fn prevent_disconnect(dp, payload) {
    extend(#{ responders: [#{ cluster: "genPowerCfg", types: ["raw"], respond: |msg, meta| {
        let data = raw_of(msg);
        if data.get(0) != 0x7a || data.get(1) != 0xd1 || data.get(10) != dp { return []; }
        let opts = frame_options(true);
        opts.remove("tsn");
        opts.endpoint = 6;
        [zcl::optional(zcl::read_response("genPowerCfg", 0xe9, payload.call(data), opts))]
    } }] })
}

/// `{8194: {value: 0n, type: 0x0e}}`
fn no_data_payload(data) { [[8194, 0x0e, 0]] }

/// `{id: {value: [data[3], 0, 0, 0, 0, 0, 0], type: data[2]}}`
fn echo_payload(id, data) { [[id, data.get(2), [data.get(3), 0, 0, 0, 0, 0, 0]]] }

fn fz_switch_state() {
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let status = msg.data.onOff;
        let n = switch type_of(status) { "bool" => if status { 1 } else { 0 }, "i64" => status, _ => 0 };
        #{ state_left: if (n & 1) != 0 { "ON" } else { "OFF" },
           state_right: if (n & 2) != 0 { "ON" } else { "OFF" } }
    } }
}

/// `livolo_socket_state` and `livolo_new_switch_state` (the same converter)
fn fz_state() {
    #{ cluster: "genPowerCfg", types: ["raw"], convert: |msg, meta| {
        let data = raw_of(msg);
        if starts_with_bytes(data, [122, 209]) { #{ state: on_off_bit(data, 14, 1) } } else { () }
    } }
}

fn fz_new_switch_state_2gang() {
    #{ cluster: "genPowerCfg", types: ["raw"], convert: |msg, meta| {
        let data = raw_of(msg);
        if !starts_with_bytes(data, [122, 209]) || data.get(10) != 7 { return (); }
        #{ state_left: on_off_bit(data, 14, 1), state_right: on_off_bit(data, 14, 2) }
    } }
}

fn fz_new_switch_state_4gang() {
    #{ cluster: "genPowerCfg", types: ["raw"], convert: |msg, meta| {
        let data = raw_of(msg);
        if !starts_with_bytes(data, [122, 209]) { return (); }
        let index = switch data.get(10) { 7 => 14, 13 => 13, _ => return () };
        #{ state_left: on_off_bit(data, index, 1), state_right: on_off_bit(data, index, 2),
           state_bottom_left: on_off_bit(data, index, 4), state_bottom_right: on_off_bit(data, index, 8) }
    } }
}

fn fz_curtain_switch_state() {
    #{ cluster: "genPowerCfg", types: ["raw"], convert: |msg, meta| {
        let data = raw_of(msg);
        if !starts_with_bytes(data, [122, 209]) || !(data.get(10) == 5 || data.get(10) == 2) {
            return ();
        }
        let status = data.get(14);
        #{ state_left: if status == 1 { "ON" } else { "OFF" },
           state_right: if status == 0 { "ON" } else { "OFF" } }
    } }
}

fn fz_dimmer_state() {
    #{ cluster: "genPowerCfg", types: ["raw"], convert: |msg, meta| {
        let data = raw_of(msg);
        if !starts_with_bytes(data, [122, 209]) { return (); }
        switch data.get(10) {
            7 => #{ state: on_off_bit(data, 14, 1) },
            13 => #{ state: on_off_bit(data, 13, 1) },
            // TODO: Unknown dp, assumed value type
            5 => {
                let value = js_number(data.get(14)) * 10;
                #{ brightness: map_number_range(value, 0, 1000, 0, 255),
                   brightness_percent: map_number_range(value, 0, 1000, 0, 100), level: value }
            }
            _ => ()
        }
    } }
}

fn fz_cover_state() {
    #{ cluster: "genPowerCfg", types: ["raw"], convert: |msg, meta| {
        let data = raw_of(msg);
        let dp = data.get(10);
        if data.get(0) != 0x7a || data.get(1) != 0xd1 { return (); }
        // `{...defaults, ...meta.state, ..}`
        let out = #{ motor_direction: "FORWARD", motor_speed: 40 };
        out += meta.state;
        let report_type = data.get(12);
        switch dp {
            0x0c | 0x0f => {
                if report_type == 0x04 {
                    // Position report
                    let position = 100 - js_number(data.get(13));
                    out.position = position;
                    out.state = if position > 0 { "OPEN" } else { "CLOSE" };
                    out.moving = dp == 0x0f;
                    return out;
                }
                if report_type == 0x12 {
                    // Speed report
                    out.motor_speed = data.get(13);
                    return out;
                }
                if report_type == 0x13 {
                    // Direction report
                    out.motor_direction = if data.byte(13) < 0x80 { "FORWARD" } else { "REVERSE" };
                    return out;
                }
                ()
            }
            // Ignore special commands used only when pairing, as these will rather be handled by `onEvent`
            0x02 | 0x03 => (),
            // Ignore general command acknowledgements, as they provide no useful information.
            0x08 => (),
            _ => {
                log_debug(`Unhandled DP ${dp} for ${meta.device.manufacturer_name}: ${data.to_hex()}`);
                ()
            }
        }
    } }
}

fn fz_hygrometer_state() {
    #{ cluster: "genPowerCfg", types: ["raw"], convert: |msg, meta| {
        let data = raw_of(msg);
        switch data.get(10) {
            14 => #{ temperature: js_number(data.get(13)) },
            12 => #{ humidity: js_number(data.get(13)) },
            _ => ()
        }
    } }
}

fn fz_illuminance_state() {
    #{ cluster: "genPowerCfg", types: ["raw"], convert: |msg, meta| {
        let data = raw_of(msg);
        let value = data.get(13);
        switch data.get(12) {
            13 => #{ illuminance: js_number(value) },
            14 => {
                let out = #{ noise_detected: value != () && value > 2 };
                let level = switch value { 1 => "silent", 2 => "normal", 3 => "lively", 4 => "noisy", _ => () };
                if level != () { out.noise_level = level; }
                out
            }
            _ => ()
        }
    } }
}

fn fz_pir_state() {
    #{ cluster: "genPowerCfg", types: ["raw"], convert: |msg, meta| {
        let data = raw_of(msg);
        if !starts_with_bytes(data, [122, 209]) || data.get(10) != 7 { return (); }
        #{ occupancy: (data.byte(14) & 1) != 0 }
    } }
}

/// `livolo_switch_state_raw`: the state of old switches (a malformed read `7c d2 15 d8 00 ..`)
/// and, from the frame a device sends after its interview (`7c d2 15 d8 80 ..`), its model
/// (herdsman sets `meta.device.modelID`, the definition it matches after a restart).
fn fz_switch_state_raw() {
    extend(#{
        from_zigbee: [#{ cluster: "genPowerCfg", types: ["raw"], convert: |msg, meta| {
            let data = raw_of(msg);
            if starts_with_bytes(data, [0x7c, 0xd2, 0x15, 0xd8, 0x00]) {
                return #{ state_left: on_off_bit(data, 15, 1), state_right: on_off_bit(data, 15, 2) };
            }
            ()
        } }],
        responders: [#{ cluster: "genPowerCfg", types: ["raw"], respond: |msg, meta| {
            let data = raw_of(msg);
            if !starts_with_bytes(data, [0x7c, 0xd2, 0x15, 0xd8, 0x80]) { return []; }
            let models = [[7, "TI0001-socket"], [5, "TI0001-curtain-switch"], [20, "TI0001-dimmer"],
                          [21, "TI0001-cover"], [13, "TI0001-pir"], [15, "TI0001-hygrometer"],
                          [12, "TI0001-illuminance"]];
            let actions = [];
            for m in models {
                if includes_bytes(data, [19, m[0], 0], 13) { actions.push(zcl::set_model_id(m[1])); }
            }
            actions
        } }]
    })
}

/// `tzLocal.livolo_socket_switch_on_off` (also of the switches): a toggle, then on the left and
/// right channels `moveToLevelWithOnOff` (level 108 for on, transition time the channel), then
/// the state written to genPowerCfg attribute 1 with the channel's bit as Livolo's data type.
fn tz_socket_switch_on_off() {
    #{ key: ["state"],
       convert_set: |key, value, meta| {
           if type_of(value) != "string" { return (); }
           let state = value.to_lower();
           let on = state == "on";
           let oldstate = if on { 108 } else { 1 };
           let postfix = meta.endpoint_name ?? "left";
           let write = |bit, data_type| zcl::write("genPowerCfg",
               [[1, data_type, [if on { bit } else { 0 }, 0, 0, 0, 0, 0, 0, 0]]], frame_options(false));
           let level = |channel| zcl::command("genLevelCtrl", "moveToLevelWithOnOff",
               #{ level: oldstate, transtime: channel, optionsMask: 0, optionsOverride: 0 });
           let actions = [toggle()];
           switch postfix {
               "left" => { actions += [level.call(1), write.call(1, 1)]; }
               "right" => { actions += [level.call(2), write.call(2, 2)]; }
               "bottom_right" => { actions.push(write.call(8, 136)); }
               "bottom_left" => { actions.push(write.call(4, 4)); }
           }
           #{ actions: actions, state: #{ state: value.to_upper() } }
       },
       convert_get: |key, meta| [toggle()] }
}

fn tz_dimmer_level() {
    #{ key: ["brightness", "brightness_percent", "level"],
       convert_set: |key, value, meta| {
           // upscale to 100
           let value = js_number(value);
           assert_number(value, key);
           let new_value = if key == "level" {
               if value >= 0 && value <= 1000 { map_number_range(value, 0, 1000, 0, 100) }
               else { throw "Dimmer level is out of range 0..1000"; }
           } else if key == "brightness_percent" {
               if value >= 0 && value <= 100 { math_round(value) }
               else { throw "Dimmer brightness_percent is out of range 0..100"; }
           } else if value >= 0 && value <= 255 {
               map_number_range(value, 0, 255, 0, 100)
           } else {
               throw "Dimmer brightness is out of range 0..255";
           };
           let write = zcl::write("genPowerCfg", [[769, 1, [new_value, 0, 0, 0, 0, 0, 0, 0]]],
               frame_options(true));
           #{ actions: [toggle(), write],
              state: #{ brightness_percent: new_value,
                        brightness: map_number_range(new_value, 0, 100, 0, 255),
                        level: new_value * 10 } }
       },
       convert_get: |key, meta| [toggle()] }
}

/// The options of the cover's writes (`frameType: 0` is a global frame anyway).
fn cover_options() { frame_options(true) }

fn tz_cover_state() {
    #{ key: ["state"],
       convert_set: |key, value, meta| {
           let data = switch value {
               "OPEN" => 0x04,
               "CLOSE" => 0x10,
               "STOP" => 0x08,
               _ => { throw `Value '${value}' is not a valid cover position (must be one of 'OPEN' or 'CLOSE')`; }
           };
           let record = #{ attribute: 0, selector: (), value: [data, 0, 0, 0, 0, 0, 0, 0] };
           #{ actions: [zcl::write_structured("genPowerCfg", [record], cover_options())],
              state: #{ moving: true } }
       } }
}

fn tz_cover_position() {
    #{ key: ["position"],
       convert_set: |key, value, meta| {
           assert_number(value, key);
           let position = 100 - value;
           let write = zcl::write("genPowerCfg", [[1025, 1, [position, 0, 0, 0, 0, 0, 0, 0]]],
               cover_options());
           #{ actions: [toggle(), write], state: #{ position: value, moving: true } }
       } }
}

fn tz_cover_options() {
    #{ key: ["options"],
       convert_set: |key, value, meta| {
           assert_object(value);
           let actions = [];
           if value.motor_direction != () {
               let direction = switch value.motor_direction {
                   "FORWARD" => 0x00,
                   "REVERSE" => 0x80,
                   _ => { throw `livolo_cover_options: ${value.motor_direction} is not a valid motor direction                      (must be one of 'FORWARD' or 'REVERSE')`; }
               };
               actions.push(zcl::write("genPowerCfg", [[4865, (), [direction, 0, 0, 0, 0, 0, 0, 0]]],
                   cover_options()));
           }
           if value.motor_speed != () {
               if value.motor_speed < 20 || value.motor_speed > 40 {
                   // after the direction's write, which herdsman has sent then
                   actions.push(zcl::fail("livolo_cover_options: Motor speed is out of range (20-40)"));
                   return #{ actions: actions };
               }
               actions.push(zcl::write("genPowerCfg",
                   [[4609, (), [value.motor_speed, 0, 0, 0, 0, 0, 0, 0]]], cover_options()));
           }
           #{ actions: actions }
       } }
}
