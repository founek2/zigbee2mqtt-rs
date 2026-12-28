// Lidl PSBZS A1 — Parkside smart watering timer
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "PSBZS A1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_htnnfasr" },
    ],
    model: "PSBZS A1",
    vendor: "Lidl",
    description: "Parkside smart watering timer",

    exposes: [
        e::battery(),
        tuya::exposes::switch_(),
        e::numeric("timer", access::STATE_SET).with_unit("min").with_description("Auto off after specific time for manual watering.").with_value_min(1).with_value_max(599),
        e::numeric("time_left", access::STATE).with_unit("min").with_description("Remaining time until the watering turns off."),
        e::binary("frost_lock", access::STATE, "ON", "OFF").with_description("Indicates if the frost guard is currently active. If the temperature drops below 5° C, device activates frost guard and disables irrigation. You need to reset the frost guard to activate irrigation again. Note: There is no way to enable frost guard manually."),
        e::enum_("reset_frost_lock", access::SET, ["RESET"]).with_description("Resets frost lock to make the device workable again."),
        e::enum_("schedule_mode", access::STATE, ["OFF", "WEEKDAY", "PERIODIC"]).with_description("Scheduling mode that is currently in use."),
        e::numeric("schedule_periodic", access::STATE_SET).with_unit("day").with_description("Watering by periodic interval: Irrigate every n days").with_value_min(0).with_value_max(7),
        e::composite("schedule_weekday", "schedule_weekday", access::STATE_SET).with_description("Watering by weekday: Irrigate individually for each day.").with_feature(e::binary("monday", access::STATE_SET, "ON", "OFF")).with_feature(e::binary("tuesday", access::STATE_SET, "ON", "OFF")).with_feature(e::binary("wednesday", access::STATE_SET, "ON", "OFF")).with_feature(e::binary("thursday", access::STATE_SET, "ON", "OFF")).with_feature(e::binary("friday", access::STATE_SET, "ON", "OFF")).with_feature(e::binary("saturday", access::STATE_SET, "ON", "OFF")).with_feature(e::binary("sunday", access::STATE_SET, "ON", "OFF")),
        e::composite("schedule_slot_1", "schedule_slot_1", access::STATE_SET).with_description("Watering time slot 1").with_feature(e::binary("state", access::STATE_SET, "ON", "OFF").with_description("On/off state of the time slot")).with_feature(e::numeric("start_hour", access::STATE_SET).with_unit("h").with_description("Starting time (hour)").with_value_min(0).with_value_max(23)).with_feature(e::numeric("start_minute", access::STATE_SET).with_unit("min").with_description("Starting time (minute)").with_value_min(0).with_value_max(59)).with_feature(e::numeric("timer", access::STATE_SET).with_unit("min").with_description("Auto off after specific time for scheduled watering.").with_value_min(1).with_value_max(599)).with_feature(e::numeric("pause", access::STATE_SET).with_unit("min").with_description("Pause after each iteration.").with_value_min(0).with_value_max(599)).with_feature(e::numeric("iterations", access::STATE_SET).with_description("Number of watering iterations. Works only if there is a pause.").with_value_min(1).with_value_max(9)),
        e::composite("schedule_slot_2", "schedule_slot_2", access::STATE_SET).with_description("Watering time slot 2").with_feature(e::binary("state", access::STATE_SET, "ON", "OFF").with_description("On/off state of the time slot")).with_feature(e::numeric("start_hour", access::STATE_SET).with_unit("h").with_description("Starting time (hour)").with_value_min(0).with_value_max(23)).with_feature(e::numeric("start_minute", access::STATE_SET).with_unit("min").with_description("Starting time (minute)").with_value_min(0).with_value_max(59)).with_feature(e::numeric("timer", access::STATE_SET).with_unit("min").with_description("Auto off after specific time for scheduled watering.").with_value_min(1).with_value_max(599)).with_feature(e::numeric("pause", access::STATE_SET).with_unit("min").with_description("Pause after each iteration.").with_value_min(0).with_value_max(599)).with_feature(e::numeric("iterations", access::STATE_SET).with_description("Number of watering iterations. Works only if there is a pause.").with_value_min(1).with_value_max(9)),
        e::composite("schedule_slot_3", "schedule_slot_3", access::STATE_SET).with_description("Watering time slot 3").with_feature(e::binary("state", access::STATE_SET, "ON", "OFF").with_description("On/off state of the time slot")).with_feature(e::numeric("start_hour", access::STATE_SET).with_unit("h").with_description("Starting time (hour)").with_value_min(0).with_value_max(23)).with_feature(e::numeric("start_minute", access::STATE_SET).with_unit("min").with_description("Starting time (minute)").with_value_min(0).with_value_max(59)).with_feature(e::numeric("timer", access::STATE_SET).with_unit("min").with_description("Auto off after specific time for scheduled watering.").with_value_min(1).with_value_max(599)).with_feature(e::numeric("pause", access::STATE_SET).with_unit("min").with_description("Pause after each iteration.").with_value_min(0).with_value_max(599)).with_feature(e::numeric("iterations", access::STATE_SET).with_description("Number of watering iterations. Works only if there is a pause.").with_value_min(1).with_value_max(9)),
        e::composite("schedule_slot_4", "schedule_slot_4", access::STATE_SET).with_description("Watering time slot 4").with_feature(e::binary("state", access::STATE_SET, "ON", "OFF").with_description("On/off state of the time slot")).with_feature(e::numeric("start_hour", access::STATE_SET).with_unit("h").with_description("Starting time (hour)").with_value_min(0).with_value_max(23)).with_feature(e::numeric("start_minute", access::STATE_SET).with_unit("min").with_description("Starting time (minute)").with_value_min(0).with_value_max(59)).with_feature(e::numeric("timer", access::STATE_SET).with_unit("min").with_description("Auto off after specific time for scheduled watering.").with_value_min(1).with_value_max(599)).with_feature(e::numeric("pause", access::STATE_SET).with_unit("min").with_description("Pause after each iteration.").with_value_min(0).with_value_max(599)).with_feature(e::numeric("iterations", access::STATE_SET).with_description("Number of watering iterations. Works only if there is a pause.").with_value_min(1).with_value_max(9)),
        e::composite("schedule_slot_5", "schedule_slot_5", access::STATE_SET).with_description("Watering time slot 5").with_feature(e::binary("state", access::STATE_SET, "ON", "OFF").with_description("On/off state of the time slot")).with_feature(e::numeric("start_hour", access::STATE_SET).with_unit("h").with_description("Starting time (hour)").with_value_min(0).with_value_max(23)).with_feature(e::numeric("start_minute", access::STATE_SET).with_unit("min").with_description("Starting time (minute)").with_value_min(0).with_value_max(59)).with_feature(e::numeric("timer", access::STATE_SET).with_unit("min").with_description("Auto off after specific time for scheduled watering.").with_value_min(1).with_value_max(599)).with_feature(e::numeric("pause", access::STATE_SET).with_unit("min").with_description("Pause after each iteration.").with_value_min(0).with_value_max(599)).with_feature(e::numeric("iterations", access::STATE_SET).with_description("Number of watering iterations. Works only if there is a pause.").with_value_min(1).with_value_max(9)),
        e::composite("schedule_slot_6", "schedule_slot_6", access::STATE_SET).with_description("Watering time slot 6").with_feature(e::binary("state", access::STATE_SET, "ON", "OFF").with_description("On/off state of the time slot")).with_feature(e::numeric("start_hour", access::STATE_SET).with_unit("h").with_description("Starting time (hour)").with_value_min(0).with_value_max(23)).with_feature(e::numeric("start_minute", access::STATE_SET).with_unit("min").with_description("Starting time (minute)").with_value_min(0).with_value_max(59)).with_feature(e::numeric("timer", access::STATE_SET).with_unit("min").with_description("Auto off after specific time for scheduled watering.").with_value_min(1).with_value_max(599)).with_feature(e::numeric("pause", access::STATE_SET).with_unit("min").with_description("Pause after each iteration.").with_value_min(0).with_value_max(599)).with_feature(e::numeric("iterations", access::STATE_SET).with_description("Number of watering iterations. Works only if there is a pause.").with_value_min(1).with_value_max(9)),
    ],

    extend: [
        extend(#{ on_event: [#{ events: ["deviceInterview:successful"], actions: [zcl::wait(10000), zcl::for_endpoints([1], [zcl::attempt([tuya::send_dp(109, tuya::DP_BOOL, false), tuya::send_dp(108, tuya::DP_BOOL, false)])])] }] }),
        tuya::base(#{ force_time_updates: true, time_start: "1970" }),
        tuya::datapoints([
            // the state, and the time left of a scheduled watering (which the device doesn't report)
            [1, (), #{ from: |v, meta| watering_state(js_truthy(v), meta) }],
            [1, "state", "onOff", #{ optimistic: false }],
            [5, "timer", "raw"],
            [6, "time_left", "raw"],
            [11, "battery", "raw"],
            [108, "frost_lock", "onOff"],
            [109, "reset_frost_lock", #{ lookup: #{ "RESET": tuya::enum_(0) } }, #{ optimistic: false }],
            [107, (), #{ from: |v, meta| {
                let is_weekday = v.byte(0) == 0;
                let value = v.byte(1);
                let weekdays = #{};
                let bit = 1;
                for day in weekday_names() {
                    weekdays[day] = if is_weekday && (value & bit) != 0 { "ON" } else { "OFF" };
                    bit *= 2;
                }
                #{
                    schedule_mode: if value == 0 { "OFF" } else if is_weekday { "WEEKDAY" } else { "PERIODIC" },
                    schedule_periodic: if is_weekday { 0 } else { value },
                    schedule_weekday: weekdays,
                }
            } }],
            [107, "schedule_periodic", #{ to: |v, meta| {
                if !in_range(v, 0, 7) { throw `Invalid value: ${js_string(v)} (expected 0 to 7)`; }
                // Note: mode value of 0 switches to disabled weekday scheduler
                buffer::from([if v > 0 { 1 } else { 0 }, v])
            } }],
            [107, "schedule_weekday", #{ to: |v, meta| {
                // the current state is the default, to allow partial updates
                let current = meta.state.schedule_weekday;
                let value = 0;
                let bit = 1;
                for day in weekday_names() {
                    let state = or_default(property(v, day), or_default(property(current, day), "OFF"));
                    if state == "ON" { value += bit; }
                    bit *= 2;
                }
                [0, value]
            } }],
            [101, "schedule_slot_1", #{ from: |v, meta| slot_from(v), to: |v, meta| slot_to(v, meta.state.schedule_slot_1) }],
            [102, "schedule_slot_2", #{ from: |v, meta| slot_from(v), to: |v, meta| slot_to(v, meta.state.schedule_slot_2) }],
            [103, "schedule_slot_3", #{ from: |v, meta| slot_from(v), to: |v, meta| slot_to(v, meta.state.schedule_slot_3) }],
            [104, "schedule_slot_4", #{ from: |v, meta| slot_from(v), to: |v, meta| slot_to(v, meta.state.schedule_slot_4) }],
            [105, "schedule_slot_5", #{ from: |v, meta| slot_from(v), to: |v, meta| slot_to(v, meta.state.schedule_slot_5) }],
            [106, "schedule_slot_6", #{ from: |v, meta| slot_from(v), to: |v, meta| slot_to(v, meta.state.schedule_slot_6) }],
        ]),
    ],

    // the minute timer of a scheduled watering, as watering_state left it
    responders: [#{
        cluster: "manuSpecificTuya",
        types: ["commandDataResponse", "commandDataReport", "commandActiveStatusReport", "commandActiveStatusReportAlt"],
        respond: |msg, meta| {
            let command = store_get(meta, "watering_timer_command");
            store_clear(meta, "watering_timer_command");
            switch command {
                "start" => [zcl::cancel_timers("watering"), watering_timer()],
                "stop" => [zcl::cancel_timers("watering")],
                _ => [],
            }
        },
    }],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 65535, 0, #{ endpoint: 1 }),
    ],
});

fn weekday_names() { ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"] }

fn or_default(value, fallback) { if value == () { fallback } else { value } }

// utils.getObjectProperty without its default
fn property(object, name) { if type_of(object) == "map" { object[name] } else { () } }

// utils.isInRange
fn in_range(value, min, max) { value >= min && value <= max }

// utils.numberWithinRange
fn within(value, min, max) { if value > max { max } else if value < min { min } else { value } }

fn slot_from(v) {
    #{
        state: if v.read_uint8(0) == 1 { "ON" } else { "OFF" },
        start_hour: within(v.read_uint8(1), 0, 23),  // device reports non-valid value 255 initially
        start_minute: within(v.read_uint8(2), 0, 59),  // device reports non-valid value 255 initially
        timer: within(v.read_uint8(3) * 60 + v.read_uint8(4), 1, 599),  // device reports non-valid value 0 initially
        pause: within(v.read_uint8(6) * 60 + v.read_uint8(7), 0, 599),
        iterations: within(v.read_uint8(9), 1, 9),  // device reports non-valid value 0 initially
    }
}

// The current slot gives the defaults, to allow partial updates
fn slot_to(value, current) {
    let setting = |name, fallback| or_default(property(value, name), or_default(property(current, name), fallback));
    let state = setting.call("state", false);
    let start_hour = setting.call("start_hour", 23);
    let start_minute = setting.call("start_minute", 59);
    let timer = setting.call("timer", 1);
    let iterations = setting.call("iterations", 1);
    let pause = setting.call("pause", 0);
    if !in_range(start_hour, 0, 23) { throw `Invalid start hour value ${js_string(start_hour)} (expected 0 to 23)`; }
    if !in_range(start_minute, 0, 59) { throw `Invalid start minute value: ${js_string(start_minute)} (expected 0 to 59)`; }
    if !in_range(timer, 1, 599) { throw `Invalid timer value: ${js_string(timer)} (expected 1 to 599)`; }
    if !in_range(iterations, 1, 9) { throw `Invalid iterations value: ${js_string(iterations)} (expected 1 to 9)`; }
    if !in_range(pause, 0, 599) { throw `Invalid pause value: ${js_string(pause)} (expected 0 to 599)`; }
    if iterations > 1 && pause == 0 { throw "Pause value must be at least 1 minute when using multiple iterations"; }
    let hours = |minutes| (minutes / 60.0).floor();
    buffer::from([
        if state == "ON" { 1 } else { 0 },
        start_hour,
        start_minute,
        hours.call(timer),
        timer % 60,
        0,  // always reported as 0
        hours.call(pause),
        pause % 60,
        0,  // always reported as 0
        iterations,
    ])
}

// The time slot that starts now: the device reports a scheduled watering as ON without a duration
fn active_slot(state) {
    let now = date_local_iso();
    let hour = parse_int(now.sub_string(11, 2));
    let minute = parse_int(now.sub_string(14, 2));
    for n in 1..=6 {
        let slot = state[`schedule_slot_${n}`];
        if property(slot, "state") == "ON" && slot.start_hour == hour && slot.start_minute == minute && slot.timer > 0 {
            return slot;
        }
    }
}

// The time of the watering in progress is kept in the store ("watering_timer_active_time_slot").
// A closure can't start timers: it leaves what to do for the responder.
fn watering_state(on, meta) {
    let key = "watering_timer_active_time_slot";
    let result = if on { #{ state: "ON" } } else { #{ state: "OFF", time_left: 0 } };
    let last = meta.state;
    let now = date_now();
    let active = store_get(meta, key);
    if active == () && on && last.schedule_mode != "OFF" && last.time_left == 0 {
        let slot = active_slot(last);
        if slot == () { return result; }
        active = #{
            // end of last watering excluding last pause
            end: now + (slot.iterations * (slot.timer + slot.pause) - slot.pause) * 60 * 1000,
            timer: slot.timer,
            iteration_start: 0,
        };
        store_put(meta, key, active);
    }
    if active == () { return result; }
    let changed = result.state != last.state;
    if now > active.end - 5000 || (on && changed && last.time_left > 0) {
        // the time slot is completed, or watering was turned on manually
        store_clear(meta, key);
        store_put(meta, "watering_timer_command", "stop");
    } else if !on && changed {
        // turned off: no reports for this iteration
        store_put(meta, "watering_timer_command", "stop");
    } else if on && changed && last.time_left == 0 {
        active.iteration_start = now;
        store_put(meta, key, active);
        if active.timer > 1 { store_put(meta, "watering_timer_command", "start"); }
        result.time_left = active.timer;
    }
    result
}

// Publishes the time left every minute, down to 1
fn watering_timer() {
    zcl::timer("watering", 60000, zcl::computed(|meta| {
        let active = store_get(meta, "watering_timer_active_time_slot");
        if active == () { return []; }
        let left = math_round((active.iteration_start + active.timer * 60000 - date_now()) / 60000.0);
        if left <= 0 { return []; }
        let publish = zcl::publish_state(#{ time_left: left });
        if left == 1 { [publish] } else { [watering_timer(), publish] }
    }))
}
