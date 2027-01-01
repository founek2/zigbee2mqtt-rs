// LinknLink eMotion Air — Battery-powered mmWave presence multi-sensor
// Port of the zigbee-herdsman-converters definition (src/devices/linknlink.ts, "eMotion Air").
// Firmware up to 1.2.6 sends the key as genOnOff / genLevelCtrl commands, later firmware as the
// button cluster 0xFC01; the radar and sampling settings are the air config cluster 0xFC00,
// written all at once (a sleepy device: press the key first to open a short fast-poll window).

const MFC = #{ manufacturer_code: 0x4231 };
const ACTIONS = ["single", "double", "triple", "hold", "release"];
const AIR_KEYS = ["freq", "trith", "absence_timeout", "radar_enable", "lx_interval", "sht_interval", "lx_thread1", "lx_thread2"];
const AIR_DEFAULTS = #{ freq: 0, trith: 1, absence_timeout: 30, radar_enable: true, lx_interval: 10, sht_interval: 30, lx_thread1: 0, lx_thread2: 1 };

// `actionFromIdOrStr`: the action of an ID, else of a name
fn action_of(id, name) {
    let n = js_number(id);
    let by_id = if n == 1 { "single" } else if n == 2 { "double" } else if n == 3 { "triple" } else if n == 4 { "hold" } else { () };
    if by_id != () { return by_id; }
    let s = if type_of(name) == "blob" { name.to_utf8() } else { name };
    if type_of(s) == "string" && global::ACTIONS.contains(s) { s } else { () }
}

// the text of `len` bytes at `from` when the frame has them
fn text_at(b, from, len) { if b.len() >= from + len { b.extract(from, len).to_utf8() } else { () } }

// `decodeButtonAction`: a command's fields, else the bytes of a raw frame
fn button_action(msg) {
    if msg.type != "raw" {
        let d = msg.data;
        return action_of(d.action_id ?? d.actionId, d.action_str ?? d.actionStr);
    }
    let b = msg.data.raw;
    if b.len() < 2 { return (); }
    let action = action_of(b[0], text_at(b, 2, b[1]));
    if action != () { return action; }
    // manufacturer specific ZCL frame: [fc][mfgLo][mfgHi][seq][cmd][payload...]
    if b.len() >= 7 && (b[0] & 0x04) != 0 && b[4] == 0x00 {
        action = action_of(b[5], text_at(b, 7, b[6]));
        if action != () { return action; }
    }
    // without a manufacturer code: [fc][seq][cmd][payload...]
    if b.len() >= 5 && (b[0] & 0x04) == 0 && b[2] == 0x00 {
        action = action_of(b[3], text_at(b, 5, b[4]));
        if action != () { return action; }
    }
    ()
}

// `decodeAirPayloadFields`: version u8, mask u16le, freq u8, trith u8, absence u16le, radar u8,
// lx interval, sht interval, lx thresholds u16le
fn air_fields(b, o) {
    if b.len() < o + 16 { return (); }
    #{
        protocol_version: b.read_uint8(o), freq: b.read_uint8(o + 3), trith: b.read_uint8(o + 4),
        absence_timeout: b.read_uint16_le(o + 5), radar_enable: b.read_uint8(o + 7) == 1,
        lx_interval: b.read_uint16_le(o + 8), sht_interval: b.read_uint16_le(o + 10),
        lx_thread1: b.read_uint16_le(o + 12), lx_thread2: b.read_uint16_le(o + 14),
    }
}

// `decodeAirConfigMessage`: a response's fields, else [status][16-byte config] or a whole frame
fn air_config_message(msg) {
    if msg.type != "raw" {
        let d = msg.data;
        if d.freq == () && d.trith == () && d.format_version == () && d.protocol_version == () && d.status == () { return (); }
        let out = #{};
        if d.status != () { out.config_status = d.status; }
        if d.format_version != () || d.protocol_version != () { out.protocol_version = d.format_version ?? d.protocol_version; }
        for k in ["freq", "trith", "absence_timeout"] { if d[k] != () { out[k] = d[k]; } }
        if d.radar_enable != () { out.radar_enable = d.radar_enable == true || d.radar_enable == 1; }
        for k in ["lx_interval", "sht_interval", "lx_thread1", "lx_thread2"] { if d[k] != () { out[k] = d[k]; } }
        return out;
    }
    let b = msg.data.raw;
    if b.len() == 17 {
        let fields = air_fields(b, 1);
        return if fields == () { () } else { #{ config_status: b[0] } + fields };
    }
    if b.len() >= 5 + 17 && (b[0] & 0x04) != 0 && (b[4] == 0x81 || b[4] == 0x82) {
        let payload = b.extract(5, b.len() - 5);
        let fields = air_fields(payload, 1);
        return if fields == () { () } else { #{ config_status: payload[0] } + fields };
    }
    ()
}

// `airFromAttrs`: the cluster's attributes, by name or ID
fn air_attributes(msg) {
    let d = msg.data;
    let out = #{};
    for entry in [["protocol_version", "protocolVersion", "0"], ["freq", "freq", "1"], ["trith", "trith", "2"],
                  ["absence_timeout", "absenceTimeout", "3"], ["radar_enable", "radarEnable", "4"], ["lx_interval", "lxInterval", "5"],
                  ["sht_interval", "shtInterval", "6"], ["lx_thread1", "lxThread1", "7"], ["lx_thread2", "lxThread2", "8"]] {
        let v = d[entry[1]] ?? d[entry[2]];
        if v == () { continue; }
        out[entry[0]] = if entry[0] == "radar_enable" { v == true || v == 1 } else { v };
    }
    if out.len() > 0 { out }
}

fn air_convert(cluster) {
    #{ cluster: cluster, types: ["commandConfigStatus", "commandGetConfigRsp", "attributeReport", "readResponse", "raw"],
       convert: |msg, meta| if msg.type == "attributeReport" || msg.type == "readResponse" { air_attributes(msg) } else { air_config_message(msg) } }
}

fn button_convert(cluster) {
    #{ cluster: cluster, types: ["commandButtonAction", "raw"],
       convert: |msg, meta| { let action = button_action(msg); if action != () { #{ action: action } } } }
}

// the settings now: the state, else the defaults
fn current_air(meta) {
    let s = meta.state ?? #{};
    let out = global::AIR_DEFAULTS;
    for k in global::AIR_KEYS { if s[k] != () { out[k] = s[k]; } }
    let r = out.radar_enable;
    out.radar_enable = r == true || r == 1 || js_string(r).to_upper() == "ON";
    out
}

fn validate_air(key, value, state) {
    let n = js_number(value);
    switch key {
        "freq" => if n < 0 || n > 4 { throw "freq must be 0..4"; },
        "trith" => if n < 1 || n > 10 { throw "trith must be 1..10"; },
        "absence_timeout" => if n < 0 || n > 510 { throw "absence_timeout must be 0..510"; },
        "lx_interval" => if n < 2 || n > 60000 { throw "lx_interval must be 2..60000"; },
        "sht_interval" => if n < 10 || n > 60000 { throw "sht_interval must be 10..60000"; },
        "lx_thread1" | "lx_thread2" => if js_number(state.lx_thread2) <= js_number(state.lx_thread1) { throw "lx_thread2 must be > lx_thread1"; },
        _ => {}
    }
}

fn air_set(key, value, meta) {
    let state = current_air(meta);
    let next = if key == "radar_enable" { value == true || value == 1 || value == "ON" || value == "on" } else { js_number(value) };
    state[key] = next;
    validate_air(key, next, state);
    // the key's bit; both thresholds when one of them changes, so the firmware checks the pair
    let mask = 0;
    for i in 0..global::AIR_KEYS.len() { if global::AIR_KEYS[i] == key { mask = 1 << i; } }
    if key == "lx_thread1" || key == "lx_thread2" { mask = (1 << 6) | (1 << 7); }
    let payload = #{
        format_version: 0x01, mask: mask, freq: js_number(state.freq), trith: js_number(state.trith),
        absence_timeout: js_number(state.absence_timeout), radar_enable: if state.radar_enable { 1 } else { 0 },
        lx_interval: js_number(state.lx_interval), sht_interval: js_number(state.sht_interval),
        lx_thread1: js_number(state.lx_thread1), lx_thread2: js_number(state.lx_thread2),
    };
    let options = global::MFC + #{ disable_default_response: true, disable_response: true, timeout: 40000 };
    let published = #{};
    published[key] = next;
    // a failure keeps the optimistic state: the request may wait for the next poll, and the
    // device's config status corrects the state
    #{ actions: [zcl::optional(zcl::command("linknlinkAirConfig", "setConfig", payload, options))], state: published }
}

device(#{
    fingerprint: [
        #{ model_id: "eMotion Air", manufacturer_name: "LinknLink" },
    ],
    model: "eMotion Air",
    vendor: "LinknLink",
    description: "Battery-powered mmWave presence multi-sensor",
    version: "0.0.1",

    exposes: [
        e::action(["single", "double", "triple", "hold", "release"]),
        e::numeric("freq", access::ALL).with_description("Radar frequency band index (0..4)").with_value_min(0).with_value_max(4).with_value_step(1),
        e::numeric("trith", access::ALL).with_description("Radar trigger threshold (1..10)").with_value_min(1).with_value_max(10).with_value_step(1),
        e::numeric("absence_timeout", access::ALL).with_unit("s").with_description("Absence timeout / HOLD time in seconds (0..510, 2s steps)").with_value_min(0).with_value_max(510).with_value_step(2),
        e::binary("radar_enable", access::ALL, true, false).with_description("Enable mmWave radar sensing"),
        e::numeric("lx_interval", access::ALL).with_unit("s").with_description("Illuminance sample interval").with_value_min(2).with_value_max(60000).with_value_step(1),
        e::numeric("sht_interval", access::ALL).with_unit("s").with_description("Temperature/humidity sample interval").with_value_min(10).with_value_max(60000).with_value_step(1),
        e::numeric("lx_thread1", access::ALL).with_description("Illuminance threshold 1 (must be < lx_thread2)").with_value_min(0).with_value_max(65535).with_value_step(1),
        e::numeric("lx_thread2", access::ALL).with_description("Illuminance threshold 2 (must be > lx_thread1)").with_value_min(0).with_value_max(65535).with_value_step(1),
    ],

    from_zigbee: [
        // firmware up to 1.2.6
        #{ cluster: "genOnOff", types: ["commandToggle"], convert: |msg, meta| #{ action: "single" } },
        #{ cluster: "genOnOff", types: ["commandOn"], convert: |msg, meta| #{ action: "double" } },
        #{ cluster: "genOnOff", types: ["commandOff"], convert: |msg, meta| #{ action: "triple" } },
        #{ cluster: "genLevelCtrl", types: ["commandMove"], convert: |msg, meta| if msg.data.movemode == 0 { #{ action: "hold" } } },
        #{ cluster: "genLevelCtrl", types: ["commandStop"], convert: |msg, meta| #{ action: "release" } },
        button_convert("linknlinkButtonAction"),
        button_convert("64513"),
        air_convert("linknlinkAirConfig"),
        air_convert("64512"),
    ],
    to_zigbee: [
        #{ key: global::AIR_KEYS,
           convert_set: |key, value, meta| air_set(key, value, meta),
           convert_get: |key, meta| [zcl::command("linknlinkAirConfig", "getConfig", #{}, global::MFC)] },
    ],

    extend: [
        custom_cluster("linknlinkButtonAction", 64513, #{  }, #{ manufacturer_code: 16945, commands: #{ "buttonAction": #{ id: 0, parameters: [#{ "name": "action_id", "type": 32 }, #{ "name": "action_str", "type": 66 }] } } }),
        custom_cluster("linknlinkAirConfig", 64512, #{ "protocolVersion": #{ id: 0, type: 32 }, "freq": #{ id: 1, type: 32 }, "trith": #{ id: 2, type: 32 }, "absenceTimeout": #{ id: 3, type: 33 }, "radarEnable": #{ id: 4, type: 16 }, "lxInterval": #{ id: 5, type: 33 }, "shtInterval": #{ id: 6, type: 33 }, "lxThread1": #{ id: 7, type: 33 }, "lxThread2": #{ id: 8, type: 33 } }, #{ manufacturer_code: 16945, commands: #{ "setConfig": #{ id: 1, parameters: [#{ "name": "format_version", "type": 32 }, #{ "name": "mask", "type": 33 }, #{ "name": "freq", "type": 32 }, #{ "name": "trith", "type": 32 }, #{ "name": "absence_timeout", "type": 33 }, #{ "name": "radar_enable", "type": 32 }, #{ "name": "lx_interval", "type": 33 }, #{ "name": "sht_interval", "type": 33 }, #{ "name": "lx_thread1", "type": 33 }, #{ "name": "lx_thread2", "type": 33 }] }, "getConfig": #{ id: 2, parameters: [] } }, commands_response: #{ "configStatus": #{ id: 129, parameters: [#{ "name": "status", "type": 32 }, #{ "name": "format_version", "type": 32 }, #{ "name": "mask", "type": 33 }, #{ "name": "freq", "type": 32 }, #{ "name": "trith", "type": 32 }, #{ "name": "absence_timeout", "type": 33 }, #{ "name": "radar_enable", "type": 32 }, #{ "name": "lx_interval", "type": 33 }, #{ "name": "sht_interval", "type": 33 }, #{ "name": "lx_thread1", "type": 33 }, #{ "name": "lx_thread2", "type": 33 }] }, "getConfigRsp": #{ id: 130, parameters: [#{ "name": "status", "type": 32 }, #{ "name": "format_version", "type": 32 }, #{ "name": "mask", "type": 33 }, #{ "name": "freq", "type": 32 }, #{ "name": "trith", "type": 32 }, #{ "name": "absence_timeout", "type": 33 }, #{ "name": "radar_enable", "type": 32 }, #{ "name": "lx_interval", "type": 33 }, #{ "name": "sht_interval", "type": 33 }, #{ "name": "lx_thread1", "type": 33 }, #{ "name": "lx_thread2", "type": 33 }] } } }),
        quirk_add_endpoint_cluster(#{ endpoint_id: 1, input_clusters: ["linknlinkAirConfig", "linknlinkButtonAction"] }),
        temperature(),
        humidity(),
        illuminance(),
        occupancy(),
        battery(),
        force_power_source("Battery"),
    ],

    // a sleepy device may answer at its next poll or after a key press
    configure: [
        zcl::computed(|meta| {
            if meta.device.get_endpoint(1) == () { return []; }
            let o = global::MFC + #{ endpoint: 1 };
            [zcl::attempt([zcl::command("linknlinkAirConfig", "getConfig", #{}, o)],
                          [zcl::optional(zcl::read("linknlinkAirConfig", ["freq", "trith", "absenceTimeout", "radarEnable", "lxInterval", "shtInterval", "lxThread1", "lxThread2"], o))])]
        }),
    ],

    on_event: [#{ events: ["deviceAnnounce", "start"],
                  actions: [zcl::optional(zcl::command("linknlinkAirConfig", "getConfig", #{}, global::MFC + #{ endpoint: 1 }))] }],
});
