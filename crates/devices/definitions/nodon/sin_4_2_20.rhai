// NodOn SIN-4-2-20 — Lighting relay switch
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SIN-4-2-20").

import "local";

device(#{
    zigbee_model: ["SIN-4-2-20"],
    model: "SIN-4-2-20",
    vendor: "NodOn",
    description: "Lighting relay switch",
    version: "0.0.1",
    ota: true,

    extend: [
        identify(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["default", 1]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
        local::switch_type_on_off("l1"),
        local::switch_type_on_off("l2"),
        local::wired_input_bind("genOnOff", 1, "l1"),
        local::wired_input_bind("genOnOff", 2, "l2"),
    ],
});
