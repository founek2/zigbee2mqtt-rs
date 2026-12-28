// RTX ZVG1 — Zigbee smart water valve
// Port of the zigbee-herdsman-converters definition (src/devices/rtx.ts, "ZVG1").
// legacy.fz.ZVG1 and the legacy.tz.ZVG1_* converters in Rhai, with herdsman's quirks: the cycle
// timers of a report after the first are published under `cycle_timer_${index / 13 + 1}`
// (`cycle_timer_1.9230769230769231`, ..: herdsman steps by 12 but divides by 13), and
// `water_consumed` is a string (`toFixed(2)`).

// minutes since midnight in two bytes → "HH:MM"
fn time_from(value, i) {
    let minutes = value[i] * 256 + value[i + 1];
    `${js_string(minutes / 60).pad_start(2, "0")}:${js_string(minutes % 60).pad_start(2, "0")}`
}

// a weekday bitmap (Su = bit 0 .. Sa = bit 6), "once" for none
fn weekdays_from(bits) {
    if bits <= 0 { return "once"; }
    let days = "";
    for (day, i) in ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] {
        if (bits & (1 << i)) != 0 { days += day; }
    }
    days
}

// convertWeekdaysTo1ByteHexArray: Mo = bit 6 .. Su = bit 0, 0 for "once"
fn weekdays_to(weekdays) {
    let nr = 0;
    if weekdays == "once" { return nr; }
    for (day, i) in ["Su", "Sa", "Fr", "Th", "We", "Tu", "Mo"] {
        if weekdays.contains(day) { nr = nr | (1 << i); }
    }
    nr
}

// convertDecimalValueTo2ByteHexArray: `Number(v).toString(16)` padded to 4, cut after 2
// characters, each part read with `parseInt(part, 16)`
fn decimal_to(value) {
    let hex = js_string(js_number(value), 16).pad_start(4, "0");
    [js_parse_int(hex.sub_string(0, 2), 16), js_parse_int(hex.sub_string(2), 16)]
}

// convertTimeTo2ByteHexArray: "HH:MM" as minutes since midnight
fn time_to(time) {
    let parts = time.split(":");
    if parts.len() != 2 { throw "Time format incorrect"; }
    let hour = js_parse_int(parts[0]);
    let minute = js_parse_int(parts[1]);
    if hour > 23 || minute > 59 { throw "Time incorrect"; }
    decimal_to(hour * 60 + minute)
}

// `value.replace(/ /g, "").split("/")`, completed with the default weekdays and active flag
fn timer_fields(value, required) {
    let text = value;
    text.replace(" ", "");
    let fields = text.split("/");
    if fields.len() < required { throw "Please check the format of the timer string"; }
    if fields.len() < required + 1 { fields.push("MoTuWeThFrSaSu"); }
    if fields.len() < required + 2 { fields.push("1"); }
    let active = js_parse_int(fields[required + 1]);
    // (Rhai's `NaN == 0` is true)
    if active.is_nan() || !(active == 0 || active == 1) { throw "Active value only 0 or 1 allowed"; }
    fields
}

// the start of a timer datapoint: delete (`[0, 4, n]`, the whole command), add (`[0, 3]`, no
// timer of this number published yet) or change (`[0, 2, n]`)
fn timer_head(key, value, meta) {
    let nr = js_parse_int(key.sub_string(key.len() - 1));
    if value == "" { return [0, 4, nr]; }
    let current = meta.state[key];
    if current == () || current == "" { [0, 3] } else { [0, 2, nr] }
}

fn key_state(key, value) { let state = #{}; state[key] = value; state }

fn cycle_timer_to(key, value, meta) {
    assert_string(value);
    let data = timer_head(key, value, meta);
    if value != "" {
        let f = timer_fields(value, 4);
        data.push(js_parse_int(f[5]));
        data.push(weekdays_to(f[4]));
        data += time_to(f[0]) + time_to(f[1]) + decimal_to(f[2]) + decimal_to(f[3]) + [0x64];
    }
    #{ actions: [tuya::send_dp(16, tuya::DP_RAW, buffer::from(data))], state: key_state(key, value) }
}

fn normal_schedule_timer_to(key, value, meta) {
    assert_string(value);
    let data = timer_head(key, value, meta);
    if value != "" {
        let f = timer_fields(value, 2);
        data += time_to(f[0]) + decimal_to(f[1]);
        data.push(weekdays_to(f[2]));
        data += [64, js_parse_int(f[3]), 0x07, 0xe6, 0x08, 0x01, 0x01];
    }
    #{ actions: [tuya::send_dp(17, tuya::DP_RAW, buffer::from(data))], state: key_state(key, value) }
}

// datapoint 16: up to 4 cycle timers of 12 bytes
fn cycle_timers_from(value) {
    let result = #{ cycle_timer_1: "", cycle_timer_2: "", cycle_timer_3: "", cycle_timer_4: "" };
    for index in range(0, 40, 12) {
        if value.len() - index <= 11 { continue; }
        let duration = value[index + 8] * 256 + value[index + 9];
        if duration > 0 {
            let pause = value[index + 10] * 256 + value[index + 11];
            let key = "cycle_timer_" + js_string(index / 13.0 + 1);
            result[key] = `${time_from(value, index + 4)} / ${time_from(value, index + 6)} / ${duration} / ${pause} / ${weekdays_from(value[index + 3])} / ${value[index + 2]}`;
        }
    }
    result
}

// datapoint 17: up to 4 schedule timers of 13 bytes
fn normal_schedule_timers_from(value) {
    let result = #{ normal_schedule_timer_1: "", normal_schedule_timer_2: "", normal_schedule_timer_3: "", normal_schedule_timer_4: "" };
    for index in range(0, 40, 13) {
        if value.len() - index <= 12 { continue; }
        let duration = value[index + 4] * 256 + value[index + 5];
        if duration > 0 {
            result[`normal_schedule_timer_${index / 13 + 1}`] = `${time_from(value, index + 2)} / ${duration} / ${weekdays_from(value[index + 6])} / ${value[index + 8]}`;
        }
    }
    result
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_akjefhj5" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_2wg5qrjy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_81isopgh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_xuflgcnz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_qtnjuoae" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_qtnjuoae" },
    ],
    model: "ZVG1",
    vendor: "RTX",
    description: "Zigbee smart water valve",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::battery(),
        e::enum_("weather_delay", access::STATE_SET, ["disabled", "24h", "48h", "72h"]),
        e::enum_("timer_state", access::STATE, ["disabled", "active", "enabled"]),
        e::numeric("timer", access::STATE_SET).with_unit("min").with_description("Auto off after specific time").with_value_min(0).with_value_max(60),
        e::numeric("timer_time_left", access::STATE).with_unit("min").with_description("Auto off timer time left"),
        e::numeric("last_valve_open_duration", access::STATE).with_unit("min").with_description("Time the valve was open when state on"),
        e::numeric("water_consumed", access::STATE).with_unit("L").with_description("Liters of water consumed"),
        e::text("cycle_timer_1", access::STATE_SET).with_description("Format 08:00 / 20:00 / 15 / 60 / MoTuWeThFrSaSu / 1 (08:00 = start time 20:00 = end time 15 = irrigation duration in minutes 60 = pause duration in minutes MoTu..= active weekdays 1 = deactivate timer with 0)"),
        e::text("cycle_timer_2", access::STATE_SET).with_description("Format 08:00 / 20:00 / 15 / 60 / MoTuWeThFrSaSu / 1 (08:00 = start time 20:00 = end time 15 = irrigation duration in minutes 60 = pause duration in minutes MoTu..= active weekdays 1 = deactivate timer with 0)"),
        e::text("cycle_timer_3", access::STATE_SET).with_description("Format 08:00 / 20:00 / 15 / 60 / MoTuWeThFrSaSu / 1 (08:00 = start time 20:00 = end time 15 = irrigation duration in minutes 60 = pause duration in minutes MoTu..= active weekdays 1 = deactivate timer with 0)"),
        e::text("cycle_timer_4", access::STATE_SET).with_description("Format 08:00 / 20:00 / 15 / 60 / MoTuWeThFrSaSu / 1 (08:00 = start time 20:00 = end time 15 = irrigation duration in minutes 60 = pause duration in minutes MoTu..= active weekdays 1 = deactivate timer with 0)"),
        e::text("normal_schedule_timer_1", access::STATE_SET).with_description("Format 08:00 / 15 / MoTuWeThFrSaSu / 1 (08:00 = start time 15 = duration in minutes MoTu..= active weekdays 1 = deactivate timer with 0)"),
        e::text("normal_schedule_timer_2", access::STATE_SET).with_description("Format 08:00 / 15 / MoTuWeThFrSaSu / 1 (08:00 = start time 15 = duration in minutes MoTu..= active weekdays 1 = deactivate timer with 0)"),
        e::text("normal_schedule_timer_3", access::STATE_SET).with_description("Format 08:00 / 15 / MoTuWeThFrSaSu / 1 (08:00 = start time 15 = duration in minutes MoTu..= active weekdays 1 = deactivate timer with 0)"),
        e::text("normal_schedule_timer_4", access::STATE_SET).with_description("Format 08:00 / 15 / MoTuWeThFrSaSu / 1 (08:00 = start time 15 = duration in minutes MoTu..= active weekdays 1 = deactivate timer with 0)"),
    ],

    from_zigbee: [
        #{ cluster: "manuSpecificTuya", types: ["commandDataResponse"],
           convert: |msg, meta| {
               let dp_value = msg.data.dpValues[0];
               let value = tuya::dp_value(dp_value);
               switch dp_value.dp {
                   1 => #{ state: on_off(value) },
                   // reported in fl. oz.
                   5 => #{ water_consumed: to_fixed(value / 33.8140226, 2) },
                   7 => #{ battery: value },
                   10 => #{ weather_delay: switch value { 1 => "24h", 2 => "48h", 3 => "72h", _ => "disabled" } },
                   // seconds
                   11 => #{ timer_time_left: value / 60.0 },
                   12 => #{ timer_state: switch value { 0 => "disabled", 1 => "active", _ => "enabled" } },
                   // seconds
                   15 => #{ last_valve_open_duration: value / 60.0 },
                   16 => cycle_timers_from(value),
                   17 => normal_schedule_timers_from(value),
                   _ => log_debug(`Unrecognized DP #${dp_value.dp} with data ${json_stringify(dp_value)}`),
               }
           } },
    ],
    to_zigbee: [
        tuya::tz_legacy_switch_state(),
        #{ key: ["weather_delay"],
           convert_set: |key, value, meta| {
               assert_string(value);
               // an unknown value is undefined, which the buffer writes as 0
               tuya::send_dp(10, tuya::DP_ENUM, switch value { "24h" => 1, "48h" => 2, "72h" => 3, _ => 0 })
           } },
        // minutes, at most 600 (10 hours), sent in seconds
        #{ key: ["timer"],
           convert_set: |key, value, meta| {
               assert_number(value);
               let timer = 60 * min(value, 600).abs();
               #{ actions: [tuya::send_dp(11, tuya::DP_VALUE, timer, #{ seq: 1, legacy: true })], state: #{ timer: value } }
           } },
        #{ key: ["cycle_timer_1", "cycle_timer_2", "cycle_timer_3", "cycle_timer_4"],
           convert_set: |key, value, meta| cycle_timer_to(key, value, meta) },
        #{ key: ["normal_schedule_timer_1", "normal_schedule_timer_2", "normal_schedule_timer_3", "normal_schedule_timer_4"],
           convert_set: |key, value, meta| normal_schedule_timer_to(key, value, meta) },
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, time_start: "2000" }),
    ],
});
