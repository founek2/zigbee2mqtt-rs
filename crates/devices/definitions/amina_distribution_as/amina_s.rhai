// Amina Distribution AS amina S — Amina S EV Charger
// Port of the zigbee-herdsman-converters definition (src/devices/amina.ts, "amina S").

const ALARMS = ["welded_relay", "wrong_voltage_balance", "rdc_dd_dc_leakage", "rdc_dd_ac_leakage", "high_temperature", "overvoltage",
                "undervoltage", "overcurrent", "car_communication_error", "charger_processing_error", "critical_overcurrent",
                "critical_powerloss", "unknown_alarm_bit_12", "unknown_alarm_bit_13", "unknown_alarm_bit_14", "unknown_alarm_bit_15"];

// a read of the energy, which the charger doesn't report; a failure is logged
fn poll_energy(msg, meta, attributes) {
    zcl::attempt([zcl::read("aminaControlCluster", attributes, #{ endpoint: msg.endpoint })],
                 [zcl::log_error(`Failed to poll energy of '${meta.device.ieee_address}' ({error})`)])
}

device(#{
    zigbee_model: ["amina S"],
    model: "amina S",
    vendor: "Amina Distribution AS",
    description: "Amina S EV Charger",
    ota: true,
    endpoints: #{ "default": 10 },

    exposes: [
        e::text("ev_status", access::STATE_GET).with_description("Current charging status"),
        e::list("alarms", access::STATE_GET, e::enum_("alarm", access::STATE_GET, ["welded_relay", "wrong_voltage_balance", "rdc_dd_dc_leakage", "rdc_dd_ac_leakage", "high_temperature", "overvoltage", "undervoltage", "overcurrent", "car_communication_error", "charger_processing_error", "critical_overcurrent", "critical_powerloss", "unknown_alarm_bit_12", "unknown_alarm_bit_13", "unknown_alarm_bit_14", "unknown_alarm_bit_15"])).with_description("List of active alarms"),
        e::binary("ev_connected", access::STATE, true, false).with_description("An EV is connected to the charger"),
        e::binary("charging", access::STATE, true, false).with_description("Power is being delivered to the EV"),
        e::binary("derated", access::STATE, true, false).with_description("Charging derated due to high temperature"),
        e::binary("alarm_active", access::STATE, true, false).with_description("An active alarm is present"),
        e::numeric("charge_limit_with_on_off", access::ALL).with_unit("A").with_description("Sets the maximum charge amperage and turns charging on/off.").with_value_min(0).with_value_max(32),
    ],

    from_zigbee: [
        #{ cluster: "aminaControlCluster", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let status = msg.data.evStatus;
               if status == () { return (); }
               let result = #{
                   ev_connected: (status & (1 << 0)) != 0,
                   charging: (status & (1 << 2)) != 0,
                   derated: (status & (1 << 15)) != 0,
               };
               let text = "Not Connected";
               if result.ev_connected { text = "EV Connected"; }
               if (status & (1 << 1)) != 0 { text = "Ready to charge"; }
               if result.charging { text = "Charging"; }
               if (status & (1 << 3)) != 0 { text = "Charging Paused"; }
               if result.derated { text += ", Derated"; }
               result.ev_status = text;
               result
           } },
        #{ cluster: "aminaControlCluster", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let alarms = msg.data.alarms;
               if alarms == () { return (); }
               let result = #{ alarm_active: false };
               if alarms != 0 {
                   let active = [];
                   for i in 0..global::ALARMS.len() { if (alarms & (1 << i)) != 0 { active.push(global::ALARMS[i]); } }
                   result.alarms = active;
                   result.alarm_active = true;
               }
               result
           } },
    ],
    responders: [
        // energy is polled while not charging, at each report of the control cluster
        #{ cluster: "aminaControlCluster", types: ["attributeReport"],
           respond: |msg, meta| if (js_int(msg.data.evStatus) & (1 << 2)) == 0 { [poll_energy(msg, meta, ["totalActiveEnergy", "lastSessionEnergy"])] } else { [] } },
        // and at each report of the power
        #{ cluster: "haElectricalMeasurement", types: ["attributeReport"],
           respond: |msg, meta| if msg.data.totalActivePower != () { [poll_energy(msg, meta, ["totalActiveEnergy"])] } else { [] } },
    ],
    to_zigbee: [
        #{ key: ["ev_status"], convert_get: |key, meta| [zcl::read("aminaControlCluster", ["evStatus"], #{ manufacturer_code: 0x143b })] },
        #{ key: ["alarms"], convert_get: |key, meta| [zcl::read("aminaControlCluster", ["alarms"], #{ manufacturer_code: 0x143b })] },
        #{ key: ["charge_limit"],
           convert_set: |key, value, meta| [zcl::command("genLevelCtrl", "moveToLevel", #{ level: value, transtime: 0, optionsMask: 0, optionsOverride: 0 })],
           convert_get: |key, meta| [zcl::read("genLevelCtrl", ["currentLevel"])] },
        #{ key: ["charge_limit_with_on_off"],
           convert_set: |key, value, meta| [zcl::command("genLevelCtrl", "moveToLevelWithOnOff", #{ level: value, transtime: 0, optionsMask: 0, optionsOverride: 0 })],
           convert_get: |key, meta| [zcl::read("genLevelCtrl", ["currentLevel"])] },
    ],

    extend: [
        custom_cluster("aminaControlCluster", 65255, #{ "alarms": #{ id: 2, type: 25, write: true }, "evStatus": #{ id: 3, type: 25, write: true }, "connectStatus": #{ id: 4, type: 25, write: true }, "singlePhase": #{ id: 5, type: 32, write: true, max: 255 }, "offlineCurrent": #{ id: 6, type: 32, write: true, max: 255 }, "offlineSinglePhase": #{ id: 7, type: 32, write: true, max: 255 }, "timeToOffline": #{ id: 8, type: 33, write: true, max: 65535 }, "enableOffline": #{ id: 9, type: 32, write: true, max: 255 }, "totalActiveEnergy": #{ id: 16, type: 35, write: true, max: 4294967295 }, "lastSessionEnergy": #{ id: 17, type: 35, write: true, max: 4294967295 } }, #{ manufacturer_code: 5179 }),
        on_off(#{ power_on_behavior: false }),
        numeric(#{ name: "charge_limit", cluster: "genLevelCtrl", attribute: "currentLevel", description: "Maximum allowed amperage draw", reporting: #{ min: 0, max: "MAX", change: 1 }, unit: "A", value_min: 6, value_max: 32, value_step: 1, access: "ALL" }),
        numeric(#{ name: "hardware_current_limit", cluster: "genLevelCtrl", attribute: "maxLevel", description: "Maximum charging current allowed by the hardware setting", unit: "A", value_min: 6, value_max: 32, access: "STATE_GET", reporting: false, entity_category: "diagnostic", homeassistant: #{ "deviceClass": "current", "name": "Hardware current limit" } }),
        numeric(#{ name: "total_active_power", cluster: "haElectricalMeasurement", attribute: "totalActivePower", description: "Instantaneous measured total active power", reporting: #{ min: "10_SECONDS", max: "MAX", change: 10 }, unit: "kW", scale: 1000, precision: 2, access: "STATE_GET" }),
        numeric(#{ name: "total_active_energy", cluster: "aminaControlCluster", attribute: "totalActiveEnergy", description: "Sum of consumed energy", unit: "kWh", scale: 1000, precision: 2, access: "STATE_GET" }),
        numeric(#{ name: "last_session_energy", cluster: "aminaControlCluster", attribute: "lastSessionEnergy", description: "Sum of consumed energy last session", unit: "kWh", scale: 1000, precision: 2, access: "STATE_GET" }),
        electricity_meter(#{ cluster: "electrical", ac_frequency: true, three_phase: true }),
        binary(#{ name: "single_phase", cluster: "aminaControlCluster", attribute: "singlePhase", description: "Enable single phase charging. A restart of charging is required for the change to take effect.", value_on: ["enable", 1], value_off: ["disable", 0], entity_category: "config" }),
        binary(#{ name: "enable_offline", cluster: "aminaControlCluster", attribute: "enableOffline", description: "Enable offline mode when connection to the network is lost", value_on: ["enable", 1], value_off: ["disable", 0], entity_category: "config" }),
        numeric(#{ name: "time_to_offline", cluster: "aminaControlCluster", attribute: "timeToOffline", description: "Time until charger will behave as offline after connection has been lost", value_min: 0, value_max: 60, value_step: 1, unit: "s", entity_category: "config" }),
        numeric(#{ name: "offline_current", cluster: "aminaControlCluster", attribute: "offlineCurrent", description: "Maximum allowed amperage draw when device is offline", value_min: 6, value_max: 32, value_step: 1, unit: "A", entity_category: "config" }),
        binary(#{ name: "offline_single_phase", cluster: "aminaControlCluster", attribute: "offlineSinglePhase", description: "Use single phase charging when device is offline", value_on: ["enable", 1], value_off: ["disable", 0], entity_category: "config" }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 10 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 10 }),
        zcl::bind("aminaControlCluster", #{ endpoint: 10 }),
        zcl::report("aminaControlCluster", "evStatus", 0, 65000, 1, #{ endpoint: 10 }),
        zcl::report("aminaControlCluster", "alarms", 0, 65000, 1, #{ endpoint: 10 }),
        zcl::read("aminaControlCluster", ["alarms", "evStatus", "connectStatus", "singlePhase", "offlineCurrent", "offlineSinglePhase", "timeToOffline", "enableOffline", "totalActiveEnergy", "lastSessionEnergy"], #{ endpoint: 10 }),
    ],
});
