// Nue / 3A NUE-ZBFLB — Smart fan light switch
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "NUE-ZBFLB").

device(#{
    zigbee_model: ["LXN56-1S27LX1.2", "LXX60-FN27LX1.0"],
    model: "NUE-ZBFLB",
    vendor: "Nue / 3A",
    description: "Smart fan light switch",

    extend: [
        device_endpoints(#{ endpoints: [["button_light", 1], ["button_fan_high", 2], ["button_fan_med", 3], ["button_fan_low", 4]] }),
        on_off(#{ endpoint_names: ["button_light", "button_fan_high", "button_fan_med", "button_fan_low"] }),
        force_power_source("Mains (single phase)"),
    ],
});
