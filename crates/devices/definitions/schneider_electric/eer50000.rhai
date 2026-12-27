// Schneider Electric EER50000 — Wiser H-Relay (HACT)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "EER50000").

import "thermostat";

device(#{
    zigbee_model: ["EH-ZB-HACT"],
    model: "EER50000",
    vendor: "Schneider Electric",
    description: "Wiser H-Relay (HACT)",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 7, 30, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device"),
        e::power(),
        e::energy(),
        e::enum_("identify", access::SET, ["0", "30", "60", "600", "900"]).with_description("Flash green tag for x seconds"),
        e::enum_("zone_mode", access::ALL, ["manual", "schedule", "energy_saver", "holiday"]),
        e::enum_("hact_config", access::ALL, ["unconfigured", "setpoint_switch", "setpoint_fip", "fip_fip"]).with_description("Input (command) and output (control) behavior of actuator"),
        e::enum_("fip_setting", access::ALL, ["comfort", "comfort_-1", "comfort_-2", "energy_saving", "frost_protection", "off"]).with_description("Output signal when operating in fil pilote mode (fip_fip)"),
    ],

    from_zigbee: [
        extend(#{
            from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| () }],
            responders: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
                respond: |msg, meta| [zcl::publish_before(thermostat::wiser_smart_thermostat_state(msg.data, msg, meta))] }],
        }),
        fz::metering(),
        fz::identify(),
    ],
    to_zigbee: [
        tz::thermostat_local_temperature(),
        tz::thermostat_occupied_heating_setpoint(),
        // tzLocal.wiser_fip_setting
        #{ key: ["fip_setting"],
           convert_set: |key, value, meta| {
               assert_string(value, key);
               if meta.state.zone_mode == () { throw "Expected string or number, got: undefined"; }
               let zonemode = get_from_lookup(meta.state.zone_mode, [["manual", 1], ["schedule", 2], ["energy_saver", 3], ["holiday", 6]]);
               let modes = [["comfort", 0], ["comfort_-1", 1], ["comfort_-2", 2], ["energy_saving", 3], ["frost_protection", 4], ["off", 5]];
               value = value.to_lower();
               validate_value(value, modes.map(|m| m[0]));
               #{ actions: [zcl::command("hvacThermostat", "wiserSmartSetFipMode",
                      #{ zonemode: zonemode, fipmode: get_from_lookup(value, modes), reserved: 0xff },
                      #{ src_endpoint: 11, disable_default_response: true })],
                  state: #{ fip_setting: value } }
           },
           convert_get: |key, meta| [zcl::read("hvacThermostat", ["wiserSmartCurrentFilPiloteMode"])] },
        // tzLocal.wiser_hact_config
        #{ key: ["hact_config"],
           convert_set: |key, value, meta| {
               assert_string(value, key);
               value = value.to_lower();
               let mode = get_from_lookup(value, [["unconfigured", 0x00], ["setpoint_switch", 0x80], ["setpoint_fip", 0x82], ["fip_fip", 0x83]]);
               #{ actions: [zcl::write("hvacThermostat", 0xe011, "bitmap8", mode)], state: #{ hact_config: value } }
           },
           convert_get: |key, meta| [zcl::read("hvacThermostat", ["wiserSmartHactConfig"])] },
        // tzLocal.wiser_zone_mode
        #{ key: ["zone_mode"],
           convert_set: |key, value, meta| {
               let mode = get_from_lookup(value, [["manual", 1], ["schedule", 2], ["energy_saver", 3], ["holiday", 6]]);
               #{ actions: [zcl::write("hvacThermostat", 0xe010, "enum8", mode)], state: #{ zone_mode: value } }
           },
           convert_get: |key, meta| [zcl::read("hvacThermostat", ["wiserSmartZoneMode"])] },
        tz::identify(),
    ],

    extend: [
        thermostat::custom_thermostat_cluster(),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 11 }),
        zcl::bind("genPowerCfg", #{ endpoint: 11 }),
        zcl::bind("hvacThermostat", #{ endpoint: 11 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 11 }),
        zcl::bind("seMetering", #{ endpoint: 11 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 11 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 11 }),
        reporting::instantaneous_demand(#{ endpoint: 11 }),
    ],
});
