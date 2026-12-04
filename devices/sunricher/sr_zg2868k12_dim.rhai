// Sunricher SR-ZG2868K12-DIM — ZigBee single color remote
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG2868K12-DIM").

device(#{
    zigbee_model: ["ZGRC-KEY-047"],
    model: "SR-ZG2868K12-DIM",
    vendor: "Sunricher",
    description: "ZigBee single color remote",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_level_ctrl(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_scenes(#{ commands: ["recall", "store"] }),
    ],
});
