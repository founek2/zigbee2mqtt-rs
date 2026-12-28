// Tuya TS0601_floor_thermostat_006 — Zigbee thermostat for electric floors with selectable internal and external sensors
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_floor_thermostat_006").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_6a4vxfnv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_0hhou4yj" },
    ],
    model: "TS0601_floor_thermostat_006",
    vendor: "Tuya",
    description: "Zigbee thermostat for electric floors with selectable internal and external sensors",
    white_label: [
        #{ vendor: "ELECTSMART", model: "EST-120Z", description: "Zigbee thermostat for electric floors", fingerprint: [#{ manufacturer_name: "_TZE204_6a4vxfnv" }] },
        #{ vendor: "ELECTSMART", model: "EST-D100Z", description: "Zigbee thermostat for electric floors", fingerprint: [#{ manufacturer_name: "_TZE204_0hhou4yj" }] },
    ],

    exposes: [
        e::climate().with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_preset(["manual", "auto"], "Mode of this device (similar to system_mode)").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9, 9, 0.1, access::STATE_SET).with_description("Temperature of the active control sensor"),
        e::numeric("internal_temperature", access::STATE).with_unit("°C").with_description("Temperature reported by the internal sensor"),
        e::numeric("external_temperature_input", access::STATE).with_unit("°C").with_description("Temperature reported by the external floor sensor"),
        e::enum_("sensor", access::STATE_SET, ["IN", "OU", "AL"]).with_description("IN: internal sensor; OU: external sensor; AL: internal control with external floor limit").with_category("config"),
        e::binary("eco_mode", access::STATE_SET, "ON", "OFF").with_label("ECO mode"),
        e::numeric("deadzone_temperature", access::STATE_SET).with_unit("°C").with_description("Heating hysteresis").with_value_min(0.5).with_value_max(5).with_value_step(0.5),
        e::child_lock(),
        tuya::exposes::schedule_all_days(access::STATE_SET, "HH:MM/C HH:MM/C HH:MM/C HH:MM/C"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [2, "preset", #{ tv02_preset: true }],
            [16, "current_heating_setpoint", "divideBy10"],
            // `local_temperature` is the temperature of the active sensor. A datapoint sees what the ones
            // before it in the message reported.
            [24, (), #{ from: |v, meta| {
                let temperature = js_number(v) / 10.0;
                let result = #{ internal_temperature: temperature };
                if meta.state.sensor != "OU" { result.local_temperature = temperature; }
                tuya::with_state(result, result)
            } }],
            [27, "local_temperature_calibration", "raw"],
            [36, "running_state", #{ lookup: #{ "heat": tuya::enum_(0), "idle": tuya::enum_(1) } }],
            [39, "child_lock", "lockUnlock"],
            [40, "eco_mode", "onOff"],
            [43, "sensor", #{
                from: |v, meta| {
                    let sensor = switch v { 0 => "IN", 1 => "AL", 2 => "OU" };
                    if sensor == () { return tuya::with_state((), #{ sensor: () }); }
                    let active = if sensor == "OU" { meta.state.external_temperature_input } else { meta.state.internal_temperature };
                    let state = #{ sensor: sensor };
                    if is_number(active) { state.local_temperature = active; }
                    tuya::with_state(sensor, state)
                },
                to: |v, meta| tuya::enum_(get_from_lookup(js_string(v).to_upper(), [["IN", 0], ["AL", 1], ["OU", 2]])),
            }],
            [102, (), #{ from: |v, meta| {
                let temperature = js_number(v) / 10.0;
                let result = #{ external_temperature_input: temperature };
                if meta.state.sensor == "OU" { result.local_temperature = temperature; }
                tuya::with_state(result, result)
            } }],
            [103, "deadzone_temperature", "divideBy10"],
            [110, "schedule_monday", "thermostatScheduleDayMultiDP"],
            [109, "schedule_tuesday", "thermostatScheduleDayMultiDP"],
            [108, "schedule_wednesday", "thermostatScheduleDayMultiDP"],
            [107, "schedule_thursday", "thermostatScheduleDayMultiDP"],
            [106, "schedule_friday", "thermostatScheduleDayMultiDP"],
            [105, "schedule_saturday", "thermostatScheduleDayMultiDP"],
            [101, "schedule_sunday", "thermostatScheduleDayMultiDP"],
        ]),
    ],
});
