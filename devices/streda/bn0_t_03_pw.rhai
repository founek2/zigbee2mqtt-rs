// STREDA BN0-T-03/PW — 4-button wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/streda.ts, "BN0-T-03/PW").

device(#{
    zigbee_model: ["BN0-T-03/PW"],
    model: "BN0-T-03/PW",
    vendor: "STREDA",
    description: "4-button wall switch",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["button_1", 3], ["button_2", 4]] }),
        action_enum_lookup(#{ cluster: "genMultistateInput", attribute: "presentValue", action_lookup: [["single_up", 1], ["double_up", 2], ["release_up", 3], ["hold_up", 4], ["single_down", 11], ["double_down", 12], ["release_down", 13], ["hold_down", 14]], endpoint_names: ["button_1", "button_2"] }),
        battery(#{ voltage_to_percentage: "3V_2100", voltage: true }),
        binary(#{ name: "battery_low", cluster: "genPowerCfg", attribute: "batteryAlarmMask", description: "Indicates if the battery of this device is almost empty", value_on: [true, 1], value_off: [false, 0], access: "STATE", entity_category: "diagnostic" }),
    ],
});
