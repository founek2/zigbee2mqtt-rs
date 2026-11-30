// Aurora AU-A1ZB2WDM-Slave — AOne Rotary Slave Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZB2WDM-Slave").

device(#{
    zigbee_model: ["WallDimmerSlave"],
    model: "AU-A1ZB2WDM-Slave",
    vendor: "Aurora",
    description: "AOne Rotary Slave Dimmer",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["default", 2], ["backlight", 3]] }),
        commands_on_off(#{ endpoint_names: ["default"] }),
        commands_level_ctrl(#{ endpoint_names: ["default"] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["backlight"] }),
    ],
});
