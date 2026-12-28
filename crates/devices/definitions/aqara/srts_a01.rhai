// Aqara SRTS-A01 — Smart radiator thermostat E1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "SRTS-A01").

import "trv";
import "presence" as time;

const DAYS = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
// The IEEE address of the sensor the thermostat thinks it is linked to
const SENSOR = "00158d00019d1b98";
const NEXT_DAY = 0x8000;

fn options() { #{ manufacturer_code: lumi::MANUFACTURER_CODE } }

// trv.decodePreset: setup mode is the state after powering the device ("F11" on the display), not
// a preset that can be set
fn decode_preset(value) {
    let result = #{ setup: value == 3 };
    if value in [0, 1, 2] { result.preset = ["manual", "auto", "away"][value]; }
    result
}

// trv.decodeHeartbeat, without the firmware version. Attribute 103 is the occupied heating
// setpoint, the away temperature or (when off) 5, so it has a property of its own.
fn decode_heartbeat(bytes) {
    let data = lumi::parse_struct(bytes);
    let result = #{};
    for key in data.keys() {
        let value = data[key];
        switch key {
            "3" => result.device_temperature = value,
            "5" => result.power_outage_count = value - 1,
            "101" => result += decode_preset(value),
            "102" => result.local_temperature = value / 100.0,
            "103" => result.internal_heating_setpoint = value / 100.0,
            "104" => result.valve_alarm = value == 1,
            "105" => result.battery = value,
        }
    }
    result
}

// trv.decodeSchedule and trv.stringifySchedule: `mon,tue|8:00,24.0|18:00,17.0|23:00,22.0|8:00,22.0`
fn schedule_text(bytes) {
    let days = [];
    for i in 0..7 { if (bytes[1] >> (i + 1)) % 2 != 0 { days.push(global::DAYS[i]); } }
    let parts = [join(days, ",")];
    for offset in [2, 8, 14, 20] {
        let minutes = bytes.read_uint16_be(offset) & 0x7fff;
        let temperature = bytes.read_uint16_be(offset + 4) / 100.0;
        let text = if is_integer(temperature) { to_fixed(temperature, 1) } else { js_string(temperature) };
        parts.push(`${minutes / 60}:${js_string(minutes % 60).pad_start(2, "0")},${text}`);
    }
    join(parts, "|")
}

// trv.parseSchedule and trv.validateSchedule
fn parse_schedule(text) {
    let parts = if js_truthy(text) { text.split("|") } else { [""] };
    let days = if js_truthy(text) { parts[0].split(",") } else { [] };
    let events = [];
    for i in 1..parts.len() {
        let event = parts[i].split(",");
        events.push(#{ time: time::parse_time(event[0]), temperature: js_parse_float(if event.len() > 1 { event[1] } else { "" }) });
    }
    for day in days {
        if !(day in global::DAYS) { throw `The value "${day}" is not a valid day (available values: ${join(global::DAYS, ", ")})`; }
    }
    if events.len() != 4 { throw "The schedule object must contain an array of 4 time/temperature events"; }
    let total = 0;
    let too_short = false;
    for i in 0..4 {
        if events[i].temperature < 5 || events[i].temperature > 30 { throw "The temperature must be between 5 and 30 °C"; }
        if i == 0 { continue; }
        let duration = events[i].time - events[i - 1].time;
        if duration < 0 { duration += 24 * 60; }
        if duration < 60 { too_short = true; }
        total += duration;
    }
    if too_short { throw "The individual times must be at least 1 hour apart"; }
    if total > 24 * 60 { throw "The start and end times must be at most 24 hours apart"; }
    #{ days: days, events: events }
}

// trv.encodeSchedule
fn encode_schedule(schedule) {
    let bytes = buffer::alloc(26);
    bytes.write_uint8(0x04, 0);
    let days = 0;
    for i in 0..7 { if global::DAYS[i] in schedule.days { days |= 1 << (i + 1); } }
    bytes.write_uint8(days, 1);
    let previous = 0;
    for i in 0..4 {
        let event = schedule.events[i];
        bytes.write_uint16_be(if event.time < previous { event.time | global::NEXT_DAY } else { event.time }, 2 + i * 6);
        bytes.write_uint16_be(event.temperature * 100, 6 + i * 6);
        previous = event.time;
    }
    bytes
}

// lumi.fromZigbee.lumi_trv
fn fz_trv() {
    extend(#{
        from_zigbee: [#{
            cluster: "manuSpecificLumi", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let result = #{};
                let on = #{ "1": true, "0": false };
                for key in msg.data.keys() {
                    let value = msg.data[key];
                    switch key {
                        "625" => result.system_mode = get_from_lookup(value, #{ "1": "heat", "0": "off" }),
                        "626" => result += decode_preset(value),
                        "627" => result.window_detection = get_from_lookup(value, on),
                        "628" => result.valve_detection = get_from_lookup(value, on),
                        "631" => result.child_lock = get_from_lookup(value, #{ "1": "LOCK", "0": "UNLOCK" }),
                        "633" => result.away_preset_temperature = to_fixed(value / 100.0, 1),
                        "635" => result.calibrated = get_from_lookup(value, on),
                        "638" => result.sensor = get_from_lookup(value, #{ "1": "external", "0": "internal", "2": "external" }),
                        "1034" => result.battery = value,
                        "634" => result.window_open = get_from_lookup(value, on),
                        "629" => result.valve_alarm = get_from_lookup(value, #{ "1": true, "0": false, "4": true }),
                        "247" => result += decode_heartbeat(value),
                        "637" => result.schedule = get_from_lookup(value, on),
                        // empty in the first message after pairing
                        // (https://github.com/Koenkk/zigbee-herdsman-converters/issues/7128)
                        "630" => if !value.is_empty() { result.schedule_settings = schedule_text(value); },
                    }
                }
                result
            },
        }],
        responders: [#{
            cluster: "manuSpecificLumi", types: ["attributeReport", "readResponse"],
            respond: |msg, meta| {
                let actions = [];
                let heartbeat = msg.data["247"];
                if heartbeat != () {
                    // genBasic has only the placeholder 0.0.0_0025
                    let version = lumi::parse_struct(heartbeat)["13"];
                    if version != () { actions.push(zcl::set_sw_build_id(trv::firmware_version(version))); }
                }
                let file_version = msg.data["238"];
                if file_version != () { actions.push(zcl::set_device_meta("lumiFileVersion", file_version)); }
                actions
            },
        }],
    })
}

fn write(attribute, data_type, value) { zcl::write("manuSpecificLumi", attribute, data_type, value, options()) }

// A frame of the sensor link: its header with a checksum, then the parameters
fn frame(counter, parameters, action) {
    let header = [0xaa, 0x71, parameters.len() + 3, 0x44, counter];
    let sum = 0;
    for byte in header { sum += byte; }
    header + [512 - sum, action, 0x41, parameters.len()] + parameters
}

// Links the thermostat to a sensor that doesn't exist, or ends that link
fn sensor_actions(value, meta) {
    let device = buffer::from_hex(meta.device.ieee_address.sub_string(2));
    let timestamp = buffer::alloc(4);
    timestamp.write_uint32_be(date_now() / 1000, 0);
    let sensor = buffer::from_hex(global::SENSOR);
    if value == "external" {
        let temperature = timestamp + [0x3d, 0x04] + device + sensor + buffer::from_hex("00010055130a0200006404cec2b6c80000000000013d6465");
        let humidity = timestamp + [0x3d, 0x05] + device + sensor + buffer::from_hex("080007fd160a020ac9e8b1b8d4dacfdfc0eb0000000000013d0465");
        return [write(65522, "octet_str", frame(0x12, temperature, 0x02)), write(65522, "octet_str", frame(0x13, humidity, 0x02))];
    }
    if value == "internal" {
        let first = timestamp + [0x3d, 0x05] + device + buffer::alloc(12);
        let second = timestamp + [0x3d, 0x04] + device + buffer::alloc(12);
        return [write(65522, "octet_str", frame(0x12, first, 0x04)), write(65522, "octet_str", frame(0x13, second, 0x04)),
                zcl::read("hvacThermostat", ["localTemp"])];
    }
    []
}

fn external_temperature_actions(value, meta) {
    if meta.state.sensor != "external" { return []; }
    let temperature = buffer::alloc(4);
    temperature.write_float_be(math_round(to_number(value) * 100), 0);
    let parameters = buffer::from_hex(global::SENSOR) + [0x00, 0x01, 0x00, 0x55] + temperature;
    [write(65522, "octet_str", frame(0x12, parameters, 0x05))]
}

// lumi.toZigbee.lumi_trv: it publishes nothing, the thermostat reports the new value
fn tz_trv() {
    #{ key: ["system_mode", "preset", "window_detection", "valve_detection", "child_lock", "away_preset_temperature", "calibrate",
             "sensor", "external_temperature_input", "identify", "schedule", "schedule_settings"],
       convert_set: |key, value, meta| switch key {
           "system_mode" => write(625, "uint8", get_from_lookup(value, [["off", 0], ["heat", 1]])),
           "preset" => write(626, "uint8", get_from_lookup(value, [["manual", 0], ["auto", 1], ["away", 2]])),
           "window_detection" => write(627, "uint8", from_bool(value)),
           "valve_detection" => write(628, "uint8", from_bool(value)),
           "child_lock" => write(631, "uint8", get_from_lookup(value, [["UNLOCK", 0], ["LOCK", 1]])),
           "away_preset_temperature" => write(633, "uint32", math_round(to_number(value, key) * 100)),
           "sensor" => sensor_actions(value, meta),
           "external_temperature_input" => external_temperature_actions(value, meta),
           "calibrate" => write(624, "uint8", 1),
           "identify" => zcl::command("genIdentify", "identify", #{ identifytime: 5 }),
           "schedule" => write(637, "uint8", from_bool(value)),
           "schedule_settings" => write(630, "octet_str", encode_schedule(parse_schedule(value))),
       },
       convert_get: |key, meta| {
           let attribute = get_from_lookup(key, [["system_mode", 0x0271], ["preset", 0x0272], ["window_detection", 0x0273], ["valve_detection", 0x0274],
               ["child_lock", 0x0277], ["away_preset_temperature", 0x0279], ["calibrated", 0x027b], ["sensor", 0x027e], ["schedule", 0x027d], ["schedule_settings", 0x0276]]);
           zcl::read("manuSpecificLumi", [attribute], options())
       } }
}

// getFromLookup(value, {false: 0, true: 1}, undefined, true)
fn from_bool(value) {
    if type_of(value) != "bool" { throw `Expected boolean, got: ${js_type(value)}`; }
    if value { 1 } else { 0 }
}

// JavaScript's typeof
fn js_type(value) {
    if is_number(value) { "number" } else if type_of(value) == "string" { "string" } else { "object" }
}

device(#{
    zigbee_model: ["lumi.airrtc.agl001"],
    model: "SRTS-A01",
    vendor: "Aqara",
    description: "Smart radiator thermostat E1",
    ota: true,

    exposes: [
        e::binary("setup", access::STATE, true, false).with_description("Indicates if the device is in setup mode (E11)").with_category("diagnostic"),
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 30, 0.5)
            .with_local_temperature(access::STATE, "Current temperature measured by the internal or external sensor")
            .with_system_mode(["off", "heat"], access::ALL)
            .with_preset(["manual", "away", "auto"]).set_access("preset", access::ALL),
        e::enum_("sensor", access::ALL, ["internal", "external"]).with_description("Select temperature sensor to use").with_category("config"),
        e::numeric("external_temperature_input", access::ALL).with_unit("°C").with_description("Input for remote temperature sensor (when sensor is set to external)").with_category("config").with_value_min(0).with_value_max(55),
        e::binary("calibrated", access::STATE, true, false).with_description("Indicates if this valve is calibrated, use the calibrate option to calibrate").with_category("diagnostic"),
        e::enum_("calibrate", access::ALL, ["calibrate"]).with_description("Calibrates the valve").with_category("config"),
        e::child_lock().with_access(access::ALL),
        e::binary("window_detection", access::ALL, true, false).with_description("Enables/disables window detection on the device").with_category("config"),
        e::binary("window_open", access::STATE, true, false).with_description("Indicates if window is open").with_category("diagnostic"),
        e::binary("valve_detection", access::ALL, true, false).with_description("Determines if temperature control abnormalities should be detected").with_category("config"),
        e::binary("valve_alarm", access::STATE, true, false).with_description("Notifies of a temperature control abnormality if valve detection is enabled (e.g., thermostat not installed correctly, valve failure or incorrect calibration, incorrect link to external temperature sensor)").with_category("diagnostic"),
        e::numeric("away_preset_temperature", access::ALL).with_unit("°C").with_description("Away preset temperature").with_category("config").with_value_min(-10).with_value_max(35),
        e::battery_voltage(),
        e::battery(),
        e::power_outage_count(false).with_description("Number of power outages (since last pairing)"),
        e::device_temperature(),
        e::binary("schedule", access::ALL, true, false).with_description("When enabled, the device will change its state based on your schedule settings").with_category("config"),
        e::text("schedule_settings", access::ALL).with_description("Smart schedule configuration (default: mon,tue,wed,thu,fri|8:00,24.0|18:00,17.0|23:00,22.0|8:00,22.0)").with_category("config"),
    ],

    from_zigbee: [
        fz_trv(),
        fz::thermostat(),
        fz::battery(),
    ],
    to_zigbee: [
        tz_trv(),
        tz::thermostat_occupied_heating_setpoint(),
    ],

    extend: [
        lumi::manu_specific_cluster(),
        quirk_checkin_interval("1_HOUR"),
        identify(#{ is_sleepy: true }),
        lumi::zigbee_ota(),
    ],

    configure: [
        zcl::read("manuSpecificLumi", [0x040a], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
