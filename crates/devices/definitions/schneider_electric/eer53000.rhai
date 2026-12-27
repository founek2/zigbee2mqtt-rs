// Schneider Electric EER53000 — Wiser radiator thermostat (VACT)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "EER53000").

import "thermostat";

// Zcl.ManufacturerCode.SCHNEIDER_ELECTRIC
const SCHNEIDER = 0x105e;

// The valve only listens for a few seconds after it reports, so a `/set` waits until then (like the
// Wiser controller). herdsman's wiserVactQueue: a new value takes the place of the one waiting.
fn queue(meta, key, value) {
    let waiting = store_get(meta, "queue", []);
    let index = waiting.index_of(|w| w.key == key);
    if index >= 0 { waiting[index].value = value; } else { waiting.push(#{ key: key, value: value }); }
    store_put(meta, "queue", waiting);
}

// wiserVactSendQueue: one after the other, a failure doesn't keep the next from being sent
fn send_queue(msg, meta) {
    let waiting = store_get(meta, "queue", []);
    store_clear(meta, "queue");
    let actions = [];
    for w in waiting {
        let request = queued_request(w.key, w.value, msg);
        if request != () { actions.push(zcl::optional(request)); }
    }
    actions
}

fn queued_request(key, value, msg) {
    let options = #{ endpoint: msg.endpoint, src_endpoint: 11, disable_default_response: true };
    let command_options = options + #{ manufacturer_code: global::SCHNEIDER };
    switch key {
        "setpoint" => {
            let zone_mode = cluster_attribute_value(msg, "hvacThermostat", "wiserSmartZoneMode");
            zcl::command("hvacThermostat", "wiserSmartSetSetpoint", #{
                operatingmode: 0,
                zonemode: if zone_mode == () { 1 } else { zone_mode },
                setpoint: cluster_attribute_value(msg, "hvacThermostat", "occupiedHeatingSetpoint"),
                reserved: 0xff,
            }, command_options)
        }
        "local_temperature_calibration" =>
            zcl::write("hvacThermostat", [["localTemperatureCalibration", math_round(value * 10)]], options),
        "keypad_lockout" => {
            let mode = switch value { "unlock" => 0, "lock1" => 1, "lock2" => 2, "lock3" => 3, "lock4" => 4, "lock5" => 5, _ => value };
            zcl::write("hvacUserInterfaceCfg", [["keypadLockout", mode]], options)
        }
        "calibrate_valve" => if value == "calibrate" { zcl::command("hvacThermostat", "wiserSmartCalibrateValve", #{}, command_options) },
        // Like the Wiser controller: threshold 4 (0.4 °C, below 4 disables detection) and interval 600 s
        "open_window_detection" => zcl::write("hvacThermostat",
            [[0xe013, "uint8", if js_truthy(value) { 4 } else { 0 }], [0xe014, "uint16", 600]],
            #{ endpoint: msg.endpoint, manufacturer_code: global::SCHNEIDER }),
    }
}

// The valve reports its manufacturer-specific attributes without the manufacturer code
fn named_data(data) {
    let names = #{
        "57360": "wiserSmartZoneMode", "57361": "wiserSmartHactConfig", "57362": "wiserSmartOpenWindowDetectionStatus",
        "57376": "wiserSmartCurrentFilPiloteMode", "57392": "wiserSmartValvePosition", "57393": "wiserSmartValveCalibrationStatus",
    };
    for id in names.keys() {
        if id in data { data[names[id]] = data[id]; }
    }
    data
}

device(#{
    zigbee_model: ["EH-ZB-VACT"],
    model: "EER53000",
    vendor: "Schneider Electric",
    description: "Wiser radiator thermostat (VACT)",

    exposes: [
        e::battery(),
        e::binary("keypad_lockout", access::STATE_SET, "lock1", "unlock").with_description("Enables/disables physical input on the device"),
        e::binary("calibrate_valve", access::STATE_SET, "calibrate", "idle").with_description("Calibrates valve on next wakeup"),
        e::enum_("valve_calibration_status", access::STATE, ["ongoing", "successful", "uncalibrated", "failed_e1", "failed_e2", "failed_e3"]),
        e::enum_("zone_mode", access::STATE_SET, ["manual", "schedule", "energy_saver", "holiday"]).with_description("Icon shown on device displays"),
        e::binary("open_window_detection", access::STATE_SET, true, false).with_description("Detect open window"),
        e::binary("window_open", access::STATE, true, false).with_description("Open window detected by the valve"),
        e::climate().with_setpoint("occupied_heating_setpoint", 7, 30, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-5, 5, 0.1, access::STATE_SET).with_pi_heating_demand(access::STATE),
    ],

    from_zigbee: [
        fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }),
        fz::hvac_user_interface(),
        extend(#{
            from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| () }],
            responders: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
                respond: |msg, meta| {
                    let state = thermostat::wiser_smart_thermostat_state(named_data(msg.data), msg, meta);
                    [zcl::publish_before(state)] + send_queue(msg, meta)
                } }],
        }),
        thermostat::wiser_smart_setpoint_command(),
        // fzLocal.cctfr6400_ignore_thermostat_read: the reads answered from the cache
    ],
    to_zigbee: [
        #{ key: ["local_temperature_calibration"],
           convert_set: |key, value, meta| {
               assert_number(value);
               queue(meta, key, value);
               #{ state: #{ local_temperature_calibration: value } }
           } },
        // tzLocal.wiser_vact_setpoint: the valve never reads its setpoint, the Wiser controller pushes it
        #{ key: ["occupied_heating_setpoint", "zone_mode"],
           convert_set: |key, value, meta| {
               let result = if key == "zone_mode" { thermostat::set_zone_mode(value) } else { thermostat::set_occupied_heating_setpoint(value) };
               queue(meta, "setpoint", ());
               result
           } },
        #{ key: ["keypad_lockout"],
           convert_set: |key, value, meta| {
               queue(meta, key, value);
               #{ state: #{ keypad_lockout: value } }
           } },
        #{ key: ["calibrate_valve"],
           convert_set: |key, value, meta| {
               queue(meta, key, value);
               #{ state: #{ calibrate_valve: value } }
           } },
        #{ key: ["open_window_detection"],
           convert_set: |key, value, meta| {
               queue(meta, key, value);
               #{ state: #{ open_window_detection: value } }
           } },
    ],

    extend: [
        // wiserRtsInstallCustomReadResponse
        schneider_electric::answer_wiser_reads(),
        thermostat::custom_thermostat_cluster(),
    ],

    configure: thermostat::configure_wiser(["genBasic", "genPowerCfg", "hvacThermostat"]) + [
        reporting::battery_voltage(#{ endpoint: 11 }),
        reporting::thermostat_temperature(#{ endpoint: 11 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 11 }),
        zcl::report("hvacUserInterfaceCfg", "keypadLockout", 60, 3600, 1, #{ endpoint: 11 }),
    ],
});
