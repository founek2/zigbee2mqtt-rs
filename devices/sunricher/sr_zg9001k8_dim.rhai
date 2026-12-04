// Sunricher SR-ZG9001K8-DIM — Zigbee 8 button wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9001K8-DIM").

device(#{
    zigbee_model: ["ZG2833K8_EU05"],
    model: "SR-ZG9001K8-DIM",
    vendor: "Sunricher",
    description: "Zigbee 8 button wall switch",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9001NK8-DIM" },
    ],
    multi_endpoint: true,

    extend: [
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4"] }),
        battery(),
        commands_level_ctrl(#{ commands: ["brightness_move_up", "brightness_move_down", "brightness_stop"], endpoint_names: ["1", "2", "3", "4"] }),
    ],
});
