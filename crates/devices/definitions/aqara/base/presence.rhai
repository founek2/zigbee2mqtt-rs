// Extends of the presence sensors FP300 and FP310 (herdsman's src/lib/lumi.ts: fp300TrackDistance,
// lumiLedDisabledNightTime). Scripts use it with `import "presence";`.

const DETECTION_RANGE = 0x019a;

fn options() { #{ manufacturer_code: lumi::MANUFACTURER_CODE } }

// The detection range is read from endpoint 1
fn read(attribute) {
    zcl::read("manuSpecificLumi", [attribute], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 })
}

fn write_detection_range(bytes) {
    zcl::write("manuSpecificLumi", global::DETECTION_RANGE, "octet_str", bytes, options())
}

// toZigbee.lumi_presence
fn tz_presence() {
    #{ key: ["presence"], convert_get: |key, meta| zcl::read("manuSpecificLumi", [0x0142], options()) }
}

// fp300TrackDistance()
fn track_distance() {
    extend(#{
        exposes: [e::enum_("track_target_distance", access::SET, ["start_tracking_distance"]).with_description("Initiate current target distance tracking.")],
        to_zigbee: [#{
            key: ["track_target_distance"],
            convert_set: |key, value, meta| zcl::write("manuSpecificLumi", 0x0198, "uint8", 1, options()),
        }],
    })
}

// parseTime("hh:mm") in minutes
fn parse_time(text) {
    let time = text;
    time.trim();
    let parts = regex_match(`^(\d{1,2}):(\d{1,2})$`, time);
    if parts == () {
        throw `Invalid time format: ${time}. Expected HH:MM format (eg. "21:30")`;
    }
    let hours = parse_int(parts[1]);
    let minutes = parse_int(parts[2]);
    if hours > 23 { throw `Invalid time format: ${time}. Hours out of bounds - should be between 0 and 23.`; }
    if minutes > 59 { throw `Invalid time format: ${time}. Minutes out of bounds - should be between 0 and 59.`; }
    hours * 60 + minutes
}

// decodeTimeFormat(value): the start and end time of 0xMMHHmmhh, () for a time that isn't one
fn decode_times(value) {
    let part = |shift| (value >> shift) & 0xff;
    let start_hour = part.call(0);
    let start_minute = part.call(8);
    let end_hour = part.call(16);
    let end_minute = part.call(24);
    if start_hour > 23 || start_minute > 59 || end_hour > 23 || end_minute > 59 { return (); }
    [`${js_string(start_hour).pad_start(2, "0")}:${js_string(start_minute).pad_start(2, "0")}`, `${js_string(end_hour).pad_start(2, "0")}:${js_string(end_minute).pad_start(2, "0")}`]
}

// lumiLedDisabledNightTime()
fn led_disabled_night_time() {
    extend(#{
        exposes: [
            e::text("schedule_start_time", access::ALL).with_description("LED disable schedule start time (HH:MM format)"),
            e::text("schedule_end_time", access::ALL).with_description("LED disable schedule end time (HH:MM format)"),
        ],
        from_zigbee: [#{
            cluster: "manuSpecificLumi", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let raw = msg.data["574"];
                if raw == () { return (); }
                let times = decode_times(raw) ?? ["--:--", "--:--"];
                #{ schedule_start_time: times[0], schedule_end_time: times[1], schedule_time_raw: raw }
            },
        }],
        to_zigbee: [#{
            key: ["schedule_start_time", "schedule_end_time"],
            convert_set: |key, value, meta| {
                assert_string(value);
                let state = #{ schedule_start_time: meta.state.schedule_start_time, schedule_end_time: meta.state.schedule_end_time };
                state[key] = value;
                let minutes = [];
                for time in [state.schedule_start_time, state.schedule_end_time] {
                    minutes.push(parse_time(if type_of(time) == "string" { time } else { "00:00" }));
                }
                let raw = (minutes[0] / 60) | ((minutes[0] % 60) << 8) | ((minutes[1] / 60) << 16) | ((minutes[1] % 60) << 24);
                state.schedule_time_raw = raw;
                if state.schedule_start_time == () { state.remove("schedule_start_time"); }
                if state.schedule_end_time == () { state.remove("schedule_end_time"); }
                #{ actions: [zcl::write("manuSpecificLumi", 574, "uint32", raw, options())], state: state }
            },
            convert_get: |key, meta| read(574),
        }],
    })
}
