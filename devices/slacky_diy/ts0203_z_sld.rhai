// Slacky-DIY TS0203-z-Sld — Tuya door/window sensor with custom firmware
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "TS0203-z-Sld").

device(#{
    zigbee_model: ["TS0203-z20-SlD"],
    model: "TS0203-z-Sld",
    vendor: "Slacky-DIY",
    description: "Tuya door/window sensor with custom firmware",
    ota: true,
    to_zigbee: [#{ key: ["door_device_number", "switch_device_number"], convert_set: |key, value, meta| { let number = get_from_lookup(value, [["model_0", 0], ["model_1", 1], ["model_2", 2], ["model_3", 3], ["model_4", 4], ["model_5", 5]]); let state = #{}; state[key] = value; #{ actions: [zcl::write("genOnOffSwitchCfg", 0xf002, "enum8", number)], state: state } }, convert_get: |key, meta| [zcl::read("genOnOffSwitchCfg", [0xf002])] }],

    extend: [
        custom_cluster("genOnOffSwitchCfg", 7, #{ "customDelayOn": #{ id: 61443, type: 32 }, "customDelayOff": #{ id: 61444, type: 32 }, "customDeviceModelNumber": #{ id: 61442, type: 48 }, "customOnCmdOff": #{ id: 61445, type: 16 }, "customOffCmdOff": #{ id: 61446, type: 16 } }),
        text(#{ name: "model_number", cluster: "genBasic", attribute: "productLabel", access: "STATE_GET", description: "Door sensor model number" }),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1"] }),
        battery(#{ voltage: true, voltage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 0, change: 0 }, voltage_reporting_config: #{ min: 3600, max: 0, change: 0 } }),
        enum_lookup(#{ name: "switch_actions", lookup: [["off", 0], ["on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        numeric(#{ name: "delay_on", unit: "sec", cluster: "genOnOffSwitchCfg", attribute: "customDelayOn", description: "Delay On", value_min: 0, value_max: 120 }),
        numeric(#{ name: "delay_off", unit: "sec", cluster: "genOnOffSwitchCfg", attribute: "customDelayOff", description: "Delay Off", value_min: 0, value_max: 120 }),
        binary(#{ name: "on_command_off", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genOnOffSwitchCfg", attribute: "customOnCmdOff", description: "Disable command 'On'" }),
        binary(#{ name: "off_command_off", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genOnOffSwitchCfg", attribute: "customOffCmdOff", description: "Disable command 'Off'" }),
    ],
});
