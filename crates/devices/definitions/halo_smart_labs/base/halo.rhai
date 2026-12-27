// Modern extends local to herdsman's src/devices/halo_smart_labs.ts. Scripts use them with
// `import "halo";` as `halo::common()` (haloCommonExtend) and `halo::weather()` (HALO+).

const MFC = #{ manufacturer_code: 0x1201 };
const WEATHER_ALERT_CODES = ["NONE", "AVA", "AVW", "BZW", "CFA", "CFW", "DSW", "EQW", "FFA", "FFS", "FFW", "FLA", "FLS", "FLW", "FRW",
    "FSW", "FZW", "HLS", "HUA", "HUW", "HWA", "HWW", "SPS", "SVA", "SVR", "SVS", "TOA", "TOR", "TRA", "TRW", "TSA", "TSW", "VOW",
    "WSA", "WSW", "ADR", "NIC", "NMN", "CAE", "LAE", "TOE", "DMO", "NAT", "NPT", "NST", "RMT", "RWT", "CDW", "CEM", "EAN", "EAT",
    "EVI", "HMW", "NUW", "RHW", "SPW", "LEW", "SMW", "??S", "??M", "??E", "??A", "??W", "BHW", "BWW", "CHW", "CWW", "DBA", "DBW",
    "DEW", "EVA", "FCW", "IBW", "IFW", "LSW", "POS", "WFA", "WFW", "EWW", "SSA", "SSW"];
const WEATHER_STATION_FREQUENCIES = ["", "162.400 MHz", "162.425 MHz", "162.450 MHz", "162.475 MHz", "162.500 MHz", "162.525 MHz", "162.550 MHz"];
const HALO_ALERT_STATES = ["safe", "pre_smoke", "smoke", "carbon_monoxide", "weather", "interconnect_smoke", "interconnect_carbon_monoxide",
    "silenced", "low_battery", "very_low_battery", "failed_battery", "end_of_life", "other", "co_test", "smoke_test"];
const HALO_TEST_STATES = ["idle", "running", "success", "fail_ion", "fail_photo", "fail_co", "fail_temperature", "fail_weather", "fail_other"];
const HALO_HUSH_STATES = ["ready", "success", "timeout", "disabled"];
// the rooms in herdsman's order, with their IDs
const HALO_ROOMS = [["none", 0xff], ["basement", 0x00], ["bedroom", 0x01], ["den", 0x02], ["dining_room", 0x03], ["downstairs", 0x04],
    ["entryway", 0x05], ["family_room", 0x06], ["game_room", 0x07], ["guest_bedroom", 0x08], ["hallway", 0x09], ["kids_bedroom", 0x0a],
    ["living_room", 0x0b], ["master_bedroom", 0x0c], ["office", 0x0d], ["study", 0x0e], ["upstairs", 0x0f], ["workout_room", 0x10]];
const DEVICE_STATUS_LOOKUP = #{ "0": "safe", "1": "low_battery", "2": "end_of_life", "4": "pre_smoke", "5": "weather", "6": "carbon_monoxide",
    "7": "smoke", "8": "other", "9": "silenced", "10": "very_low_battery", "11": "failed_battery", "14": "co_test", "16": "smoke_test",
    "18": "interconnect_carbon_monoxide", "19": "interconnect_smoke" };
const TEST_STATUS_LOOKUP = #{ "0": "success", "1": "fail_ion", "2": "fail_photo", "3": "fail_co", "4": "fail_temperature", "5": "fail_weather",
    "6": "fail_other", "7": "running" };
const HUSH_STATUS_LOOKUP = #{ "0": "success", "1": "timeout", "2": "ready", "3": "disabled" };

// `DEVICE_STATUS_LOOKUP[status] ?? fallback`: a table keyed by the number's text
fn lookup_or(table, value, fallback) { table[js_string(value)] ?? fallback }

fn require_endpoint(meta, id) {
    if meta.device.get_endpoint(id) == () {
        throw `Failed to find endpoint ${id} on Halo device ${meta.device.ieee_address}`;
    }
}

// JavaScript's `\s`
fn is_space(c) {
    c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\x0b' || c == '\x0c' || c == '\u00a0' || c == '\u1680'
        || (c >= '\u2000' && c <= '\u200a') || c == '\u2028' || c == '\u2029' || c == '\u202f' || c == '\u205f'
        || c == '\u3000' || c == '\ufeff'
}

// `normalizeHaloRoom`: trimmed, lower case, each run of white space as `_`
fn normalize_room(value) {
    if value == () { throw "room value is required"; }
    let text = js_string(value);
    text.trim();
    text.make_lower();
    let normalized = "";
    let in_space = false;
    for c in text {
        if is_space(c) {
            if !in_space { normalized += "_"; }
            in_space = true;
        } else {
            normalized += c;
            in_space = false;
        }
    }
    for room in global::HALO_ROOMS { if room[0] == normalized { return room; } }
    throw `Unsupported room value '${js_string(value)}'`;
}

fn room_name(id) {
    for room in global::HALO_ROOMS { if room[1] == id { return room[0]; } }
    "none"
}

fn names(list) { let out = []; for r in list { out.push(r[0]); } out }

// haloZoneStatus: smoke and the device's flags on endpoint 1, carbon monoxide on endpoint 3
fn zone_status() {
    extend(#{
        exposes: [
            e::smoke(), e::carbon_monoxide(), e::tamper(), e::battery_low(),
            e::binary("test", access::STATE, true, false).with_description("Indicates whether the device is being tested"),
            e::binary("mains_power_connected", access::STATE, true, false).with_description("Indicates whether mains power is currently available").with_category("diagnostic"),
        ],
        from_zigbee: [
            fz::ias_enroll(),
            #{ cluster: "ssIasZone", types: ["commandStatusChangeNotification", "attributeReport", "readResponse"], convert: |msg, meta| {
                let zone_status = if "zonestatus" in msg.data { msg.data.zonestatus } else { msg.data.zoneStatus };
                if zone_status == () { return; }
                let payload = #{};
                if msg.endpoint == 1 {
                    payload.smoke = (zone_status & 1) > 0;
                    payload.tamper = (zone_status & (1 << 2)) > 0;
                    payload.battery_low = (zone_status & (1 << 3)) > 0;
                    payload.test = (zone_status & (1 << 8)) > 0;
                    payload.mains_power_connected = !((zone_status & (1 << 7)) > 0);
                } else if msg.endpoint == 3 {
                    payload.carbon_monoxide = (zone_status & 1) > 0;
                }
                if payload.len() > 0 { payload }
            } },
        ],
        configure: [zcl::computed(|meta| {
            let steps = [];
            for id in [1, 3] {
                if meta.device.get_endpoint(id) == () { continue; }
                steps += [zcl::bind("ssIasZone", #{ endpoint: id }), zcl::read("ssIasZone", ["zoneStatus"], #{ endpoint: id })];
            }
            steps
        })],
    })
}

// haloDeviceStatus: the alert state and the room announced, on endpoint 4
fn device_status() {
    extend(#{
        exposes: [
            e::enum_("halo_alert_state", access::STATE, global::HALO_ALERT_STATES).with_description("Device state reported by the manufacturer cluster").with_category("diagnostic"),
            e::enum_("room", access::STATE_SET, names(global::HALO_ROOMS)).with_description("Spoken room name used in Halo announcements"),
        ],
        from_zigbee: [#{ cluster: "haloDeviceStatus", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let payload = #{};
            let status = msg.data.deviceStatus;
            if status != () {
                let mapped = lookup_or(global::DEVICE_STATUS_LOOKUP, status, "other");
                payload.halo_alert_state = mapped;
                payload.weather_alert = mapped == "weather";
            }
            if msg.data.room != () { payload.room = room_name(msg.data.room); }
            if payload.len() > 0 { payload }
        } }],
        to_zigbee: [#{ key: ["room"], convert_set: |key, value, meta| {
            let room = normalize_room(value);
            require_endpoint(meta, 4);
            #{ actions: [zcl::write("haloDeviceStatus", [["room", room[1]]], global::MFC + #{ endpoint: 4 })], state: #{ room: room[0] } }
        } }],
        configure: [zcl::computed(|meta| {
            if meta.device.get_endpoint(4) == () { return []; }
            [zcl::bind("64768", #{ endpoint: 4 }), zcl::read("haloDeviceStatus", ["deviceStatus", "room"], global::MFC + #{ endpoint: 4 })]
        })],
    })
}

// the hush and test commands: `String(value).toLowerCase()`, one of two values
fn control_command(command, key, value, meta, values, start) {
    if value == () { throw "Value must be provided"; }
    let normalized = js_string(value);
    normalized.make_lower();
    if !values.contains(normalized) { throw `Value must be one of '${values[0]}' or '${values[1]}'`; }
    require_endpoint(meta, 4);
    let payload = #{ value: if normalized == "start" { start } else { 1 - start } };
    let state = #{};
    state[key] = normalized;
    #{ actions: [zcl::command("haloControl", command, payload, global::MFC + #{ endpoint: 4, disable_default_response: true })], state: state }
}

// haloControl: the self-test and hush state, on endpoint 4
fn control() {
    extend(#{
        exposes: [
            e::enum_("halo_test_result", access::STATE, global::HALO_TEST_STATES).with_description("Result of the most recent self-test").with_category("diagnostic"),
            e::binary("test_in_progress", access::STATE, true, false).with_description("Indicates whether a test is running").with_category("diagnostic"),
            e::enum_("halo_hush_state", access::STATE, global::HALO_HUSH_STATES).with_description("Current hush status").with_category("diagnostic"),
            e::binary("hush_active", access::STATE, true, false).with_description("Indicates whether the alarm is hushed").with_category("diagnostic"),
            e::enum_("hush", access::SET, ["start", "stop"]).with_description("Start or cancel hush mode"),
            e::enum_("test_cycle", access::SET, ["start", "cancel"]).with_description("Start or cancel the built-in test"),
        ],
        from_zigbee: [#{ cluster: "haloControl", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let payload = #{};
            if msg.data.testStatus != () {
                let mapped = lookup_or(global::TEST_STATUS_LOOKUP, msg.data.testStatus, "idle");
                payload.halo_test_result = mapped;
                payload.test_in_progress = mapped == "running";
            }
            if msg.data.hushStatus != () {
                let mapped = lookup_or(global::HUSH_STATUS_LOOKUP, msg.data.hushStatus, "ready");
                payload.halo_hush_state = mapped;
                payload.hush_active = mapped == "success";
            }
            if payload.len() > 0 { payload }
        } }],
        to_zigbee: [
            // HALO_HUSH_START is 0, HALO_HUSH_STOP 1
            #{ key: ["hush"], convert_set: |key, value, meta| control_command("haloHush", "hush", value, meta, ["start", "stop"], 0) },
            // HALO_TEST_START is 1, HALO_TEST_CANCEL 0
            #{ key: ["test_cycle"], convert_set: |key, value, meta| control_command("haloTest", "test_cycle", value, meta, ["start", "cancel"], 1) },
        ],
        configure: [zcl::computed(|meta| {
            if meta.device.get_endpoint(4) == () { return []; }
            [zcl::bind("64769", #{ endpoint: 4 }), zcl::read("haloControl", ["testStatus", "hushStatus"], global::MFC + #{ endpoint: 4 })]
        })],
    })
}

// haloSensors: the CO concentration, on endpoint 4
fn sensors() {
    extend(#{
        exposes: [
            e::numeric("co_ppm", access::STATE).with_description("Current CO concentration reported by the detector").with_unit("ppm").with_category("diagnostic"),
        ],
        from_zigbee: [#{ cluster: "haloSensors", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            if msg.data.coPpm != () { #{ co_ppm: msg.data.coPpm } }
        } }],
        configure: [zcl::computed(|meta| {
            if meta.device.get_endpoint(4) == () { return []; }
            let ep = #{ endpoint: 4 };
            [
                zcl::bind("64770", ep),
                zcl::read("haloSensors", ["coPpm"], global::MFC + ep),
                // m.setupAttributes: bind, report, then a read whose failure is ignored
                zcl::bind("haloSensors", ep),
                zcl::report("haloSensors", 2, 10, 3600, 1, ep),
                zcl::optional(zcl::read("haloSensors", [2], ep)),
            ]
        })],
    })
}

// haloCommonExtend
fn common() {
    [
        device_endpoints(#{ endpoints: [["default", 1], ["light", 2]] }),
        custom_cluster("haloDeviceStatus", 64768, #{ "deviceStatus": #{ id: 0, type: 48 }, "room": #{ id: 2, type: 48 } }, #{ manufacturer_code: 4609 }),
        custom_cluster("haloControl", 64769, #{ "testStatus": #{ id: 0, type: 48 }, "hushStatus": #{ id: 1, type: 48 } }, #{ manufacturer_code: 4609, commands: #{ "haloTest": #{ id: 0, parameters: [#{ "name": "value", "type": 32 }] }, "haloHush": #{ id: 1, parameters: [#{ "name": "value", "type": 32 }] } } }),
        custom_cluster("haloSensors", 64770, #{ "coPpm": #{ id: 2, type: 41 } }, #{ manufacturer_code: 4609 }),
        zone_status(),
        device_status(),
        control(),
        sensors(),
        light(#{ color: #{ modes: ["hs"], enhanced_hue: false }, configure_reporting: true, effect: false, power_on_behavior: false, endpoint_names: ["light"] }),
        battery(#{ percentage: true, voltage: true, voltage_reporting: true }),
        temperature(),
        humidity(),
        pressure(),
    ]
}

// `normalizeWeatherStation`
fn weather_station(value) {
    let n = js_number(value);
    if type_of(n) == "i64" { n = n.to_float(); }
    if !n.is_finite() || n.floor() != n { throw "weather_station must be an integer between 1 and 7"; }
    if n < 1.0 || n > 7.0 { throw "weather_station must be between 1 and 7"; }
    n.to_int()
}

fn pad6(text) { while text.len() < 6 { text = "0" + text; } text }

// `normalizeWeatherLocation`: up to six digits, kept with its leading zeros
fn weather_location(value) {
    let raw = if type_of(value) == "i64" || type_of(value) == "f64" { js_string(value) } else if value == () { "" } else { js_string(value) };
    raw.trim();
    let digits = raw.len() >= 1 && raw.len() <= 6;
    for c in raw { if c < '0' || c > '9' { digits = false; } }
    if !digits { throw "weather_location must be a numeric SAME code up to 6 digits"; }
    let padded = pad6(raw);
    #{ numeric: parse_int(padded), padded: padded }
}

fn text_list(list) {
    let out = [];
    for entry in list { out.push(if type_of(entry) == "string" { entry } else if entry == () { "" } else { js_string(entry) }); }
    out
}

// `parseWeatherAlertList`: a list, a JSON list, or codes separated by commas or white space
fn weather_alert_list(value) {
    if value == () { return []; }
    let raw = ();
    if type_of(value) == "array" {
        raw = text_list(value);
    } else if type_of(value) == "string" {
        let trimmed = value;
        trimmed.trim();
        if trimmed.starts_with("[") && trimmed.ends_with("]") {
            try { let parsed = parse_json(trimmed); if type_of(parsed) == "array" { raw = text_list(parsed); } } catch {}
        }
        if raw == () {
            raw = [];
            let current = "";
            for c in trimmed {
                if c == ',' || is_space(c) {
                    if current != "" { raw.push(current); }
                    current = "";
                } else {
                    current += c;
                }
            }
            if current != "" { raw.push(current); }
        }
    } else {
        raw = [js_string(value)];
    }
    let unique = [];
    for entry in raw {
        let code = entry;
        code.make_upper();
        if !global::WEATHER_ALERT_CODES.contains(code) { throw `Unsupported weather alert code: ${entry}`; }
        if !unique.contains(code) { unique.push(code); }
    }
    unique
}

fn alert_id(code) {
    for i in 0..global::WEATHER_ALERT_CODES.len() { if global::WEATHER_ALERT_CODES[i] == code { return i; } }
    ()
}

// `encodeWeatherAlertBitmaps`: IDs 1-32 in event 1, 33-62 in event 2, 63-80 in event 3
fn encode_alerts(alerts) {
    let events = [0, 0, 0];
    for alert in alerts {
        let id = alert_id(alert);
        if id <= 0 { continue; }
        if id <= 32 { events[0] = events[0] | (1 << (id - 1)); }
        else if id <= 62 { events[1] = events[1] | (1 << (id - 33)); }
        else if id <= 80 { events[2] = events[2] | (1 << (id - 63)); }
    }
    events
}

// `decodeWeatherAlertBitmaps`: the codes of the bits set, in the order of their IDs
fn decode_alerts(state) {
    let codes = global::WEATHER_ALERT_CODES;
    let set = [];
    set.pad(codes.len(), false);
    for entry in [[state.event1, 1], [state.event2, 33], [state.event3, 63]] {
        if entry[0] == () { continue; }
        let bitmap = js_int(entry[0]) & 0xffffffff;
        for bit in 0..32 {
            let id = entry[1] + bit;
            if (bitmap & (1 << bit)) != 0 && id < codes.len() { set[id] = true; }
        }
    }
    let out = [];
    for id in 0..codes.len() { if set[id] { out.push(codes[id]); } }
    out
}

fn weather_write(meta, attributes, state) {
    require_endpoint(meta, 5);
    #{ actions: [zcl::write("haloWeather", attributes, global::MFC + #{ endpoint: 5 })], state: state }
}

// haloWeather (HALO+): the weather radio on endpoint 5. herdsman keeps the three alert bitmaps
// in `meta.state.haloWeather`, zigbee2mqtt's state, so they are published with it.
fn weather() {
    let alert_states = global::WEATHER_ALERT_CODES + ["UNKNOWN"];
    extend(#{
        exposes: [
            e::binary("weather_alert", access::STATE, true, false).with_description("Indicates an active NOAA/SAME weather alert").with_category("diagnostic"),
            e::enum_("current_weather_alert", access::STATE, alert_states).with_description("Current NOAA/SAME event code reported by the detector").with_category("diagnostic"),
            e::list("weather_alerts_interest", access::STATE_SET, e::enum_("alert", access::STATE_SET, global::WEATHER_ALERT_CODES).with_description("Alert code"))
                .with_description("NOAA/SAME event codes that should trigger the Halo+ speaker").with_category("config"),
            e::text("weather_location", access::STATE_SET).with_description("SAME location code (000000-999999) announced by the weather radio").with_category("config"),
            e::numeric("weather_station", access::STATE_SET).with_value_min(1).with_value_max(7).with_description("Weather radio preset (1-7)").with_category("config"),
            e::text("weather_frequency", access::STATE).with_description("Frequency of the selected weather radio preset").with_category("diagnostic"),
            e::enum_("weather_playing_state", access::STATE, ["quiet", "playing"]).with_description("Current playback state of the weather radio").with_category("diagnostic"),
            e::enum_("weather_playback", access::SET, ["play", "stop"]).with_description("Start or stop the weather radio audio"),
        ],
        from_zigbee: [#{ cluster: "haloWeather", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let d = msg.data;
            let payload = #{};
            // `ensureHaloWeatherMetaState`: the state gets `haloWeather` at the first report
            let kept = (meta.state ?? #{}).haloWeather;
            let weather = kept ?? #{};
            if d.weatherAlertStatus != () {
                let id = d.weatherAlertStatus;
                let codes = global::WEATHER_ALERT_CODES;
                payload.current_weather_alert = if type_of(id) == "i64" && id >= 0 && id < codes.len() { codes[id] } else { "UNKNOWN" };
                payload.weather_alert = id != 0;
            }
            if d.weatherMute != () { payload.weather_playing_state = if js_number(d.weatherMute) == 1 { "playing" } else { "quiet" }; }
            if d.weatherLocation != () { payload.weather_location = pad6(js_string(d.weatherLocation)); }
            if d.weatherStation != () {
                let station = d.weatherStation;
                if station >= 1 && station <= 7 {
                    payload.weather_station = station;
                    payload.weather_frequency = global::WEATHER_STATION_FREQUENCIES[station];
                }
            }
            let changed = false;
            for k in [["weatherEvent1", "event1"], ["weatherEvent2", "event2"], ["weatherEvent3", "event3"]] {
                if d[k[0]] != () { weather[k[1]] = d[k[0]]; changed = true; }
            }
            if changed { payload.weather_alerts_interest = decode_alerts(weather); }
            if changed || kept == () { payload.haloWeather = weather; }
            if payload.len() > 0 { payload }
        } }],
        to_zigbee: [
            #{ key: ["weather_playback"], convert_set: |key, value, meta| {
                if value == () { throw "Value must be provided"; }
                let normalized = if type_of(value) == "bool" { if value { "play" } else { "stop" } } else { let s = js_string(value); s.make_lower(); s };
                if normalized != "play" && normalized != "stop" { throw "Value must be 'play' or 'stop'"; }
                require_endpoint(meta, 5);
                let payload = #{ value: if normalized == "play" { 1 } else { 0 } };
                #{ actions: [zcl::command("haloWeather", "weatherRadioPlay", payload, global::MFC + #{ endpoint: 5, disable_default_response: true })],
                   state: #{ weather_playback: normalized, weather_playing_state: if normalized == "play" { "playing" } else { "quiet" } } }
            } },
            #{ key: ["weather_station"], convert_set: |key, value, meta| {
                if value == () { throw "Value must be provided"; }
                let station = weather_station(value);
                weather_write(meta, [["weatherStation", station]], #{ weather_station: station, weather_frequency: global::WEATHER_STATION_FREQUENCIES[station] })
            } },
            #{ key: ["weather_location"], convert_set: |key, value, meta| {
                if value == () { throw "Value must be provided"; }
                let location = weather_location(value);
                weather_write(meta, [["weatherLocation", location.numeric]], #{ weather_location: location.padded })
            } },
            #{ key: ["weather_alerts_interest"], convert_set: |key, value, meta| {
                if value == () { throw "Value must be provided"; }
                let alerts = weather_alert_list(value);
                let events = encode_alerts(alerts);
                weather_write(meta, [["weatherEvent1", events[0]], ["weatherEvent2", events[1]], ["weatherEvent3", events[2]]], #{ weather_alerts_interest: alerts })
            } },
        ],
        configure: [zcl::computed(|meta| {
            if meta.device.get_endpoint(5) == () { return []; }
            [zcl::bind("64771", #{ endpoint: 5 }),
             zcl::read("haloWeather", ["weatherAlertStatus", "weatherMute", "weatherLocation", "weatherEvent1", "weatherEvent2", "weatherEvent3", "weatherStation"], global::MFC + #{ endpoint: 5 })]
        })],
    })
}
