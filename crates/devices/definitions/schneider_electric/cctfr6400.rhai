// Schneider Electric CCTFR6400 — Temperature/Humidity measurement with thermostat interface
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "CCTFR6400").

import "local";
import "thermostat";

// The thermostat keeps no boost state of its own: about 8 seconds after the last center button press
// it sends one schneiderWiserThermostatBoost command and forgets about the boost. The coordinator
// saves the setpoint, applies the boost temperature and restores the saved setpoint when the boost
// ends or is cancelled on the device (option `boost_auto_honor`, on by default). The last setpoint
// written wins: one set from outside or with +/- after the boost started cancels the restore.
const BOOST_TIMER = "cctfr6400_boost_timer";

// cctfr6400BoostWipe: forgets a pending boost without touching the setpoint
fn forget_boost(meta) {
    [zcl::cancel_timers(global::BOOST_TIMER)] + forget_saved_setpoint(meta)
}

// The boost is kept in device.meta, so that a restart resumes it
fn forget_saved_setpoint(meta) {
    let saved = meta.device.meta;
    if saved.cctfr6400BoostSavedSetpoint == () && saved.cctfr6400BoostEndTime == () { return []; }
    [zcl::set_device_meta("cctfr6400BoostSavedSetpoint", ()), zcl::set_device_meta("cctfr6400BoostEndTime", ())]
}

fn save_setpoint(setpoint) {
    zcl::save_attributes("hvacThermostat", #{ occupiedHeatingSetpoint: setpoint }, #{ endpoint: 1 })
}

// cctfr6400BoostStartTimer, with cctfr6400BoostRestore when it ends
fn start_boost_timer(ms) {
    [
        zcl::cancel_timers(global::BOOST_TIMER),
        zcl::timer(global::BOOST_TIMER, ms, zcl::computed(|meta| {
            let saved = meta.device.meta.cctfr6400BoostSavedSetpoint;
            let steps = forget_saved_setpoint(meta);
            if saved == () { return steps; }
            steps + [save_setpoint(saved), zcl::publish_state(#{ occupied_heating_setpoint: saved / 100.0 })]
        })),
    ]
}

// cctfr6400BoostResume, after a restart
fn resume_boost(meta) {
    let end = meta.device.meta.cctfr6400BoostEndTime;
    if end == () { return []; }
    if meta.options.boost_auto_honor == false { return forget_boost(meta); }
    start_boost_timer(if end <= date_now() { 0 } else { (end - date_now()).to_int() })
}

// The setpoint the device reads, `()` when none is cached
fn cached_setpoint(msg) {
    let setpoint = cluster_attribute_value(msg, "hvacThermostat", "occupiedHeatingSetpoint");
    if setpoint == () { return (); }
    setpoint = js_number(setpoint);
    if setpoint.is_nan() { () } else { setpoint.to_int() }
}

// What a converter changes besides the state, for the responder that runs after it
fn leave_steps(meta, steps) {
    store_put(meta, "steps", steps);
}

fn take_steps(msg, meta) {
    let steps = store_get(meta, "steps");
    store_clear(meta, "steps");
    if steps == () { return []; }
    let actions = [];
    if steps.forget_boost { actions += forget_boost(meta); }
    if steps.start_boost != () {
        let boost = steps.start_boost;
        if boost.saved != () {
            actions.push(zcl::set_device_meta("cctfr6400BoostSavedSetpoint", boost.saved));
            actions.push(zcl::set_device_meta("cctfr6400BoostEndTime", boost.end));
            actions += start_boost_timer(boost.end - date_now());
        }
    }
    if steps.setpoint != () { actions.push(save_setpoint(steps.setpoint)); }
    actions
}

fn ui_action(msg, meta) {
    let data = js_string(msg.data.deviceInfo).split(",");
    if data[0] != "UI" || data.len() < 2 || data[1] == "" { return (); }
    let button = data[1];
    let result = #{ action: to_snake_case(button) };
    let awake = store_get(meta, "screenAwake", false);
    let lockout = cluster_attribute_value(msg, "hvacUserInterfaceCfg", "keypadLockout");
    let locked = lockout != () && js_number(lockout) != 0;
    // While the boost selection is open (center press seen), +/- presses change the device's own boost
    // target, not the setpoint. It ends with the boost command or when the screen sleeps.
    let selecting = store_get(meta, "boostSelecting", false);
    switch button {
        "ScreenWake" => store_put(meta, "screenAwake", true),
        "ScreenSleep" => {
            store_put(meta, "screenAwake", false);
            store_put(meta, "boostSelecting", false);
        }
        "ButtonPressCenterDown" if awake && !locked => store_put(meta, "boostSelecting", true),
        "ButtonPressMinusDown" | "ButtonPressPlusDown" if awake && !locked && !selecting => {
            let setpoint = cached_setpoint(msg);
            if setpoint == () { setpoint = 400; }
            setpoint += if button == "ButtonPressMinusDown" { -50 } else { 50 };
            leave_steps(meta, #{ forget_boost: true, setpoint: setpoint });
            result.occupied_heating_setpoint = setpoint / 100.0;
        }
    }
    result
}

fn boost(msg, meta) {
    store_put(meta, "boostSelecting", false);
    let data = msg.data;
    let enable = data.enable == 1;
    // Cancel = enable 0, duration 0, temperature 0xFFF.
    let result = #{
        action: if enable { "boost_set" } else { "boost_cancel" },
        boost_duration: if enable { data.duration } else { 0 },
        boost_temperature: if enable { data.temperature / 100.0 } else { () },
    };
    if meta.options.boost_auto_honor == false { return result; }
    let saved = meta.device.meta.cctfr6400BoostSavedSetpoint;
    if enable {
        // a new boost while one runs keeps the setpoint saved first
        if saved == () { saved = cached_setpoint(msg); }
        let end = date_now() + data.duration * 60000;
        leave_steps(meta, #{ forget_boost: false, start_boost: #{ saved: saved, end: end }, setpoint: data.temperature });
        result.occupied_heating_setpoint = data.temperature / 100.0;
    } else {
        leave_steps(meta, #{ forget_boost: true, setpoint: saved });
        if saved != () { result.occupied_heating_setpoint = saved / 100.0; }
    }
    result
}

device(#{
    fingerprint: [
        #{ model_id: "Thermostat", manufacturer_name: "Schneider Electric" },
    ],
    model: "CCTFR6400",
    vendor: "Schneider Electric",
    description: "Temperature/Humidity measurement with thermostat interface",
    ota: true,

    exposes: [
        e::enum_("keypad_lockout", access::STATE_SET, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
        e::humidity(),
        e::battery(),
        e::battery_voltage(),
        e::action(["screen_sleep", "screen_wake", "button_press_plus_down", "button_press_center_down", "button_press_minus_down", "boost_set", "boost_cancel"]),
        e::numeric("boost_duration", access::STATE).with_unit("min").with_description("Duration in minutes of the last boost committed on the device (0 when cancelled)"),
        e::numeric("boost_temperature", access::STATE).with_unit("°C").with_description("Target temperature of the last boost committed on the device"),
        e::climate().with_setpoint("occupied_heating_setpoint", 4, 30, 0.5, access::SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_pi_heating_demand(access::SET),
    ],

    from_zigbee: [
        fz::battery(#{ dont_divide_percentage: true }),
        thermostat::fz_temperature(),
        fz::humidity(),
        fz::thermostat(),
        // fzLocal.schneider_ui_action
        extend(#{
            from_zigbee: [#{ cluster: "wiserDeviceInfo", types: ["attributeReport"],
                convert: |msg, meta| if !already_processed(msg, meta) { ui_action(msg, meta) } }],
            responders: [#{ cluster: "wiserDeviceInfo", types: ["attributeReport"], respond: |msg, meta| take_steps(msg, meta) }],
        }),
        // fzLocal.cctfr6400_boost
        extend(#{
            from_zigbee: [#{ cluster: "hvacThermostat", types: ["commandSchneiderWiserThermostatBoost"],
                options: [e::binary("boost_auto_honor", access::SET, true, false).with_label("Auto honor boost")
                    .with_description("Handle a boost started from the device's center button by temporarily applying the boost temperature as the setpoint and restoring the previous setpoint when the boost duration ends or the boost is cancelled on the device (default true). Disable this when an external automation implements its own boost policy based on the boost_set/boost_cancel actions.")],
                convert: |msg, meta| if !already_processed(msg, meta) { boost(msg, meta) } }],
            responders: [#{ cluster: "hvacThermostat", types: ["commandSchneiderWiserThermostatBoost"], respond: |msg, meta| take_steps(msg, meta) }],
        }),
        // fzLocal.cctfr6400_ignore_thermostat_read: the reads answered from the cache
        // fzLocal.cctfr6400_ignore_setpoint_raise_lower: the device also sends this command for every +/-
        // press, which ui_action has applied already
        #{ cluster: "hvacThermostat", types: ["commandSetpointRaiseLower"], convert: |msg, meta| () },
    ],
    to_zigbee: [
        // What the device reads from the cache
        #{ key: ["system_mode"],
           convert_set: |key, value, meta| {
               let mode = switch value {
                   "off" => 0, "auto" => 1, "cool" => 3, "heat" => 4, "emergency_heating" => 5, "precooling" => 6, "fan_only" => 7, "dry" => 8, "sleep" => 9
               };
               #{ actions: [zcl::save_attributes("hvacThermostat", #{ systemMode: mode })], state: #{ system_mode: value } }
           } },
        // An external setpoint write overrules a pending boost: the setpoint from before is no longer
        // restored
        #{ key: ["occupied_heating_setpoint"],
           convert_set: |key, value, meta| {
               let result = thermostat::set_occupied_heating_setpoint(value);
               result.actions = forget_boost(meta) + result.actions;
               result
           } },
        #{ key: ["control_sequence_of_operation"],
           convert_set: |key, value, meta| {
               let sequence = switch value {
                   "cooling_only" => 0, "cooling_with_reheat" => 1, "heating_only" => 2, "heating_with_reheat" => 3,
                   "cooling_and_heating_4-pipes" => 4, "cooling_and_heating_4-pipes_with_reheat" => 5, _ => value
               };
               #{ actions: [zcl::save_attributes("hvacThermostat", #{ ctrlSeqeOfOper: sequence })], state: #{ control_sequence_of_operation: value } }
           } },
        #{ key: ["pi_heating_demand"],
           convert_set: |key, value, meta|
               #{ actions: [zcl::save_attributes("hvacThermostat", #{ pIHeatingDemand: value })], state: #{ pi_heating_demand: value } } },
        local::tz_wiser_keypad_lockout(),
    ],

    extend: [
        // cctfr6400InstallCustomReadResponse
        schneider_electric::answer_thermostat_reads(),
        extend(#{ on_event: [
            #{ events: ["start"], actions: |event, meta| resume_boost(meta) },
            #{ events: ["deviceOptionsChanged"], actions: |event, meta| if meta.options.boost_auto_honor == false { forget_boost(meta) } },
        ] }),
        thermostat::custom_thermostat_cluster(),
        custom_cluster("wiserDeviceInfo", 65027, #{ "deviceInfo": #{ id: 32, type: 66, write: true } }),
    ],

    configure: [
        zcl::save_attributes("genBasic", #{ zclVersion: 3 }, #{ endpoint: 1 }),
        zcl::save_attributes("hvacThermostat", #{ schneiderWiserSpecific: 1, systemMode: 4, ctrlSeqeOfOper: 2 }, #{ endpoint: 1 }),
        zcl::save_attributes("hvacUserInterfaceCfg", #{ keypadLockout: 0 }, #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::humidity(#{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
