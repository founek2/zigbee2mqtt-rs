// Custom devices (DiY) AirWick_nRF52840 — AirWick smart aerosol dispenser
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "AirWick_nRF52840").
// herdsman's `airwickRetry` is `zcl::retry(n, ms, .., #{ growing_pause: true })`; the clock sync a
// report of an unsynchronized time starts is throttled per device in the store (herdsman: a
// module-level map by IEEE address).

const SCHEDULE_INFO = "Mon–Fri 07:00–22:00; Sat–Sun 09:00–22:00; every 30 min; duration is configured separately";
const DAYS = [["mon", "Monday"], ["tue", "Tuesday"], ["wed", "Wednesday"], ["thu", "Thursday"], ["fri", "Friday"], ["sat", "Saturday"], ["sun", "Sunday"]];
// AIRWICK_LIION_CURVE_X2: [millivolts, percent * 2]
const LIION_CURVE_X2 = [
    [4200, 200], [4180, 196], [4160, 192], [4140, 188], [4120, 184], [4100, 180], [4080, 176], [4060, 171],
    [4040, 166], [4020, 160], [4000, 154], [3980, 148], [3960, 142], [3940, 135], [3920, 128], [3900, 120],
    [3880, 112], [3860, 104], [3840, 96], [3820, 88], [3800, 80], [3780, 72], [3760, 64], [3740, 56],
    [3720, 48], [3700, 40], [3680, 32], [3660, 25], [3640, 19], [3620, 14], [3600, 10], [3580, 7],
    [3560, 5], [3540, 3], [3520, 2], [3500, 1], [3400, 0],
];
const CLOCK_SYNC_THROTTLE_MS = 60000;

fn types() { ["attributeReport", "readResponse"] }

fn is_finite_number(v) { v.is_finite() }

// airwickBatteryPercent(value): `()` outside 2500..4400 mV
fn battery_percent(value) {
    let mv = js_number(value);
    if !is_finite_number(mv) || mv < 2500 || mv > 4400 { return (); }
    let curve = global::LIION_CURVE_X2;
    if mv >= curve[0][0] { return 100; }
    for i in 1..curve.len() {
        let high_mv = curve[i - 1][0];
        let high_x2 = curve[i - 1][1];
        let low_mv = curve[i][0];
        let low_x2 = curve[i][1];
        if mv >= low_mv {
            let x2 = low_x2 + (((mv - low_mv) * (high_x2 - low_x2) + ((high_mv - low_mv) / 2.0).floor()) / (high_mv - low_mv)).floor();
            return x2 / 2.0;
        }
    }
    0
}

fn pad2(n) { let t = js_string(n); if t.len() < 2 { "0" + t } else { t } }

// airwickMinutesToTime(value): "HH:MM", "—" outside a day
fn minutes_to_time(value) {
    let minutes = js_number(value);
    if !is_finite_number(minutes) || minutes < 0 || minutes > 1439 { return "—"; }
    let hours = (minutes / 60.0).floor();
    `${pad2(hours)}:${pad2(minutes - hours * 60)}`
}

// airwickTimeToMinutes(value)
fn time_to_minutes(value) {
    let text = js_string(value);
    text.trim();
    let m = regex_match(`^(\d{1,2}):(\d{2})$`, text);
    if m == () { throw "Time must be entered as HH:MM, e.g. 07:30"; }
    let hours = js_parse_int(m[1]).to_int();
    let minutes = js_parse_int(m[2]).to_int();
    if hours > 23 || minutes > 59 { throw "Invalid time; allowed range is 00:00–23:59"; }
    hours * 60 + minutes
}

// airwickTimezoneMinutes(meta): the published timezone, else UTC+3
fn timezone_minutes(meta) {
    let hours = js_number(if meta.state == () { () } else { meta.state.timezone_hours });
    if is_finite_number(hours) { math_round(hours * 60) } else { 180 }
}

// airwickFormatZigbeeTime(value, timezoneMinutes): "DD.MM.YYYY HH:MM"
fn format_zigbee_time(value, timezone) {
    let seconds = js_number(value);
    if !is_finite_number(seconds) || seconds <= 0 || seconds >= 4294967295.0 { return "—"; }
    let iso = date_iso(946684800000.0 + (seconds + js_number(timezone) * 60) * 1000);
    // YYYY-MM-DDTHH:MM:SS.sssZ
    let date = iso.split("T");
    let ymd = date[0].split("-");
    `${ymd[2]}.${ymd[1]}.${ymd[0]} ${date[1].sub_string(0, 5)}`
}

// airwickSyncClock(device): the time since 2000 in seconds
fn sync_clock() {
    zcl::computed(|meta| {
        if meta.device.get_endpoint(10) == () { throw "AirWick endpoint 10 not found"; }
        let time = math_round((date_now() - 946684800000) / 1000.0);
        [zcl::write("airwickCtrl", [["syncTime", time]], #{ endpoint: 10 })]
    })
}

// airwickRetry(operation)
fn retried(action) { zcl::retry(3, 350, [action], #{ growing_pause: true }) }

// the bind and reporting a configure of the mode and time-valid extends adds
fn bind_and_report(attribute) {
    zcl::computed(|meta| {
        if meta.device.get_endpoint(10) == () { throw "AirWick endpoint 10 not found"; }
        [retried(zcl::bind("airwickCtrl", #{ endpoint: 10 })),
         // no reportable change, as herdsman (a discrete type has none)
         retried(zcl::report("airwickCtrl", attribute, 0, 3600, (), #{ endpoint: 10 }))]
    })
}

// airwickSprayAction()
fn spray_action() {
    extend(#{
        exposes: [e::enum_("spray", access::SET, ["SPRAY"]).with_label("Spray")
            .with_description("One action triggers one spray. This control has no persistent state.")],
        to_zigbee: [#{ key: ["spray"],
            convert_set: |key, value, meta| #{ actions: [zcl::command("genOnOff", "on", #{})], state: #{ spray: () } } }],
    })
}

// airwickMode()
fn mode() {
    [
        without_from_zigbee(enum_lookup(#{ name: "mode", cluster: "airwickCtrl", attribute: "mode",
            lookup: [["OFF", 0], ["AUTO", 1], ["SCHEDULE", 2], ["PROGRAMMABLE", 3]],
            description: "Current mode set by the physical selector", label: "Mode", access: "STATE_GET", reporting: false })),
        extend(#{
            from_zigbee: [#{ cluster: "airwickCtrl", types: types(), convert: |msg, meta| {
                if msg.data.mode == () { return (); }
                let names = ["OFF", "AUTO", "SCHEDULE", "PROGRAMMABLE"];
                let n = js_number(msg.data.mode);
                let name = if is_integer(n) && n >= 0 && n < 4 { names[n.to_int()] } else { "UNKNOWN" };
                #{ mode: name, schedule_info: global::SCHEDULE_INFO }
            } }],
            exposes: [e::text("schedule_info", access::STATE).with_label("SCHEDULE").with_description("Built-in schedule; no editing required.")],
            configure: [bind_and_report("mode")],
        }),
    ]
}

// airwickBattery()
fn battery() {
    [
        without_from_zigbee(numeric(#{ name: "battery", cluster: "airwickCtrl", attribute: "batteryMv", description: "Battery level",
            label: "Battery level", unit: "%", value_min: 0, value_max: 100, value_step: 0.5, access: "STATE_GET", reporting: false })),
        extend(#{ from_zigbee: [#{ cluster: "airwickCtrl", types: types(), convert: |msg, meta| {
            if msg.data.batteryMv == () { return (); }
            let battery = battery_percent(msg.data.batteryMv);
            if battery == () { () } else { #{ battery: battery } }
        } }] }),
    ]
}

// airwickProgramTime(name, attribute, label)
fn program_time(name, attribute, label) {
    [
        without_to_zigbee(without_exposes(without_from_zigbee(numeric(#{ name: name, cluster: "airwickCtrl", attribute: attribute,
            description: "HH:MM", access: "STATE_GET", reporting: false })))),
        extend(#{
            exposes: [e::text(name, access::ALL).with_label(label).with_description("HH:MM").with_category("config")],
            // the numeric's converter, settable
            to_zigbee: [#{ key: [name],
                convert_set: |key, value, meta| {
                    let minutes = time_to_minutes(value);
                    let state = #{};
                    state[key] = minutes_to_time(minutes);
                    #{ actions: [zcl::write("airwickCtrl", [[attribute, minutes]])], state: state }
                },
                convert_get: |key, meta| [zcl::read("airwickCtrl", [attribute])] }],
            from_zigbee: [#{ cluster: "airwickCtrl", types: types(), convert: |msg, meta| {
                let value = msg.data[attribute];
                if value == () { return (); }
                let r = #{};
                r[name] = minutes_to_time(value);
                r
            } }],
        }),
    ]
}

// airwickFormattedTime(name, attribute, label)
fn formatted_time(name, attribute, label) {
    [
        without_exposes(without_from_zigbee(numeric(#{ name: name, cluster: "airwickCtrl", attribute: attribute, description: label,
            access: "STATE_GET", reporting: #{ min: 0, max: "1_HOUR", change: 1 } }))),
        extend(#{
            exposes: [e::text(name, access::STATE_GET).with_label(label).with_category("diagnostic")],
            from_zigbee: [#{ cluster: "airwickCtrl", types: types(), convert: |msg, meta| {
                let value = msg.data[attribute];
                if value == () { return (); }
                let timezone = if msg.data.timezoneMin != () { js_number(msg.data.timezoneMin) } else { timezone_minutes(meta) };
                let r = #{};
                r[name] = format_zigbee_time(value, timezone);
                r
            } }],
        }),
    ]
}

// airwickTimeValid(): an unsynchronized time starts a clock sync, at most once a minute
fn time_valid() {
    [
        without_exposes(without_from_zigbee(enum_lookup(#{ name: "time_valid", cluster: "airwickCtrl", attribute: "timeValid",
            lookup: [["OFF", false], ["ON", true]], description: "Whether device time is synchronized", access: "STATE_GET", reporting: false }))),
        extend(#{
            exposes: [e::binary("time_valid", access::STATE_GET, "ON", "OFF").with_label("Time synchronized").with_category("diagnostic")],
            from_zigbee: [#{ cluster: "airwickCtrl", types: types(), convert: |msg, meta| {
                if msg.data.timeValid == () { return (); }
                #{ time_valid: if js_truthy(msg.data.timeValid) { "ON" } else { "OFF" } }
            } }],
            responders: [#{ cluster: "airwickCtrl", types: types(), respond: |msg, meta| {
                if msg.data.timeValid == () || js_truthy(msg.data.timeValid) { return []; }
                let now = date_now();
                let last = store_get(meta, "airwick_clock_sync") ?? 0;
                if now - last < global::CLOCK_SYNC_THROTTLE_MS { return []; }
                store_put(meta, "airwick_clock_sync", now);
                [zcl::attempt([sync_clock()], [])]
            } }],
            configure: [bind_and_report("timeValid")],
        }),
    ]
}

// airwickResetCounter()
fn reset_counter() {
    extend(#{
        exposes: [e::enum_("reset_counter", access::SET, ["RESET"]).with_label("Reset counter").with_category("config")],
        to_zigbee: [#{ key: ["reset_counter"],
            convert_set: |key, value, meta| #{ actions: [zcl::write("airwickCtrl", [["resetCounter", true]])], state: #{ reset_counter: (), spray_count: 0 } } }],
    })
}

// airwickClockSync(): at configure, and after a start or an announcement (failures ignored)
fn clock_sync() {
    extend(#{
        configure: [retried(sync_clock())],
        on_event: [
            #{ events: ["start"], actions: [zcl::wait(800), zcl::attempt([zcl::retry(2, 500, [sync_clock()], #{ growing_pause: true })], [])] },
            // Non-fatal for a sleepy end device.
            #{ events: ["deviceAnnounce"], actions: [zcl::wait(1200), zcl::attempt([sync_clock()], [])] },
        ],
    })
}

// airwickProgramDay(day, slot)
fn program_day(key, label, slot) {
    let prefix = `program_${key}`;
    let r = [
        binary(#{ name: `${prefix}_enabled`, cluster: "airwickCtrl", attribute: `program${slot}Enabled`, value_on: ["ON", true], value_off: ["OFF", false],
            description: "Enable this weekday program", label: `PROGRAM — ${label}: enabled`, entity_category: "config" }),
    ];
    r += program_time(`${prefix}_start`, `program${slot}StartMin`, `PROGRAM — ${label}: start`);
    r += program_time(`${prefix}_end`, `program${slot}EndMin`, `PROGRAM — ${label}: end`);
    r.push(numeric(#{ name: `${prefix}_interval_min`, cluster: "airwickCtrl", attribute: `program${slot}IntervalMin`, description: "Spray interval for this weekday program",
            label: `PROGRAM — ${label}: interval`, unit: "min", value_min: 1, value_max: 1440, value_step: 1, entity_category: "config" }));
    r
}

fn program_days() {
    let r = [];
    let slot = 1;
    for day in global::DAYS {
        r += program_day(day[0], day[1], slot);
        slot += 1;
    }
    r
}

device(#{
    zigbee_model: ["AirWick_nRF52840"],
    model: "AirWick_nRF52840",
    vendor: "Custom devices (DiY)",
    description: "AirWick smart aerosol dispenser",

    extend: [
        custom_cluster("airwickCtrl", 64512, #{ "mode": #{ id: 0, type: 48, write: true, max: 3 }, "autoIntervalMin": #{ id: 1, type: 33, write: true, max: 1440 }, "scheduleDays": #{ id: 2, type: 32, write: true, max: 127 }, "scheduleStartMin": #{ id: 3, type: 33, write: true, max: 1439 }, "scheduleEndMin": #{ id: 4, type: 33, write: true, max: 1439 }, "scheduleIntervalMin": #{ id: 5, type: 33, write: true, max: 1440 }, "timezoneMin": #{ id: 6, type: 41, write: true, min: -720, max: 840 }, "sprayCount": #{ id: 7, type: 35 }, "lastSprayReason": #{ id: 8, type: 32, max: 5 }, "lastSprayTime": #{ id: 9, type: 226 }, "nextSprayTime": #{ id: 10, type: 226 }, "timeValid": #{ id: 11, type: 16 }, "physicalMode": #{ id: 13, type: 32 }, "resetCounter": #{ id: 14, type: 16, write: true }, "settingsVersion": #{ id: 15, type: 32 }, "syncTime": #{ id: 16, type: 35, write: true }, "batteryMv": #{ id: 17, type: 33 }, "sprayDurationMs": #{ id: 18, type: 33, write: true, min: 300, max: 1000 }, "program1Enabled": #{ id: 32, type: 16, write: true }, "program1Days": #{ id: 33, type: 32, write: true, max: 127 }, "program1StartMin": #{ id: 34, type: 33, write: true, max: 1439 }, "program1EndMin": #{ id: 35, type: 33, write: true, max: 1439 }, "program1IntervalMin": #{ id: 36, type: 33, write: true, max: 1440 }, "program2Enabled": #{ id: 40, type: 16, write: true }, "program2Days": #{ id: 41, type: 32, write: true, max: 127 }, "program2StartMin": #{ id: 42, type: 33, write: true, max: 1439 }, "program2EndMin": #{ id: 43, type: 33, write: true, max: 1439 }, "program2IntervalMin": #{ id: 44, type: 33, write: true, max: 1440 }, "program3Enabled": #{ id: 48, type: 16, write: true }, "program3Days": #{ id: 49, type: 32, write: true, max: 127 }, "program3StartMin": #{ id: 50, type: 33, write: true, max: 1439 }, "program3EndMin": #{ id: 51, type: 33, write: true, max: 1439 }, "program3IntervalMin": #{ id: 52, type: 33, write: true, max: 1440 }, "program4Enabled": #{ id: 56, type: 16, write: true }, "program4Days": #{ id: 57, type: 32, write: true, max: 127 }, "program4StartMin": #{ id: 58, type: 33, write: true, max: 1439 }, "program4EndMin": #{ id: 59, type: 33, write: true, max: 1439 }, "program4IntervalMin": #{ id: 60, type: 33, write: true, max: 1440 }, "program5Enabled": #{ id: 64, type: 16, write: true }, "program5Days": #{ id: 65, type: 32, write: true, max: 127 }, "program5StartMin": #{ id: 66, type: 33, write: true, max: 1439 }, "program5EndMin": #{ id: 67, type: 33, write: true, max: 1439 }, "program5IntervalMin": #{ id: 68, type: 33, write: true, max: 1440 }, "program6Enabled": #{ id: 72, type: 16, write: true }, "program6Days": #{ id: 73, type: 32, write: true, max: 127 }, "program6StartMin": #{ id: 74, type: 33, write: true, max: 1439 }, "program6EndMin": #{ id: 75, type: 33, write: true, max: 1439 }, "program6IntervalMin": #{ id: 76, type: 33, write: true, max: 1440 }, "program7Enabled": #{ id: 80, type: 16, write: true }, "program7Days": #{ id: 81, type: 32, write: true, max: 127 }, "program7StartMin": #{ id: 82, type: 33, write: true, max: 1439 }, "program7EndMin": #{ id: 83, type: 33, write: true, max: 1439 }, "program7IntervalMin": #{ id: 84, type: 33, write: true, max: 1440 } }),
        force_power_source("Battery"),
        spray_action(),
        mode(),
        numeric(#{ name: "battery_v", cluster: "airwickCtrl", attribute: "batteryMv", description: "Battery voltage", label: "Battery voltage", unit: "V", value_step: 0.001, scale: 1000, access: "STATE_GET", reporting: #{ min: 30, max: "1_HOUR", change: 10 } }),
        battery(),
        numeric(#{ name: "spray_duration_ms", cluster: "airwickCtrl", attribute: "sprayDurationMs", description: "Shared by OFF, AUTO, SCHEDULE and PROGRAMMABLE; persists when switching modes.", label: "Spray duration", unit: "ms", value_min: 300, value_max: 1000, value_step: 10 }),
        numeric(#{ name: "auto_interval_min", cluster: "airwickCtrl", attribute: "autoIntervalMin", description: "Spray interval in AUTO mode", label: "AUTO: interval", unit: "min", value_min: 1, value_max: 1440, value_step: 1, entity_category: "config" }),
        program_days(),
        numeric(#{ name: "timezone_hours", cluster: "airwickCtrl", attribute: "timezoneMin", description: "UTC timezone", label: "UTC timezone", unit: "h", value_min: -12, value_max: 14, value_step: 0.5, scale: 60, entity_category: "config" }),
        numeric(#{ name: "spray_count", cluster: "airwickCtrl", attribute: "sprayCount", description: "Number of sprays", label: "Spray counter", value_min: 0, access: "STATE_GET", reporting: #{ min: 0, max: "1_HOUR", change: 1 } }),
        reset_counter(),
        enum_lookup(#{ name: "last_spray_reason", cluster: "airwickCtrl", attribute: "lastSprayReason", lookup: [["None", 0], ["Zigbee", 1], ["Button", 2], ["AUTO", 3], ["SCHEDULE", 4], ["PROGRAM", 5]], description: "Reason for the last spray", label: "Last spray reason", access: "STATE_GET", reporting: #{ min: 0, max: "1_HOUR", change: 1 }, entity_category: "diagnostic" }),
        formatted_time("last_spray_time", "lastSprayTime", "Last spray"),
        formatted_time("next_spray_time", "nextSprayTime", "Next spray"),
        time_valid(),
        clock_sync(),
    ],
});
