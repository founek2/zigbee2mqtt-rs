// Shelly S4DM-0010WW — Dimmer 0/1-10V PM Gen4
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// The light is endpoint 1. Endpoints 2-4 send on/off commands (action on_2, ...) and endpoint 4
// also window covering and level control commands (open_4, brightness_step_up_4, ...).
// All endpoints are named, so like zigbee2mqtt, reports of the light are published with the
// endpoint name (state_1, brightness_1) while power / current / voltage / energy are not.

device(#{
    fingerprint: [#{ model_id: "Dimmer 0-1/10", manufacturer_name: "Shelly" }],
    model: "S4DM-0010WW",
    vendor: "Shelly",
    description: "Dimmer 0/1-10V PM Gen4",
    extend: [
        device_endpoints(#{
            endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["239", 239]],
            multi_endpoint_skip: ["power", "current", "voltage", "energy"],
        }),
        light(),
        electricity_meter(),
        commands_on_off(#{ endpoint_names: ["2", "3", "4"] }),
        commands_window_covering(#{ endpoint_names: ["4"] }),
        commands_level_ctrl(#{ endpoint_names: ["4"] }),
        shelly::custom_clusters(),
        shelly::wifi_setup(),
        identify(),
    ],
});
