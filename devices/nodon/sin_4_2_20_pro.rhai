// NodOn SIN-4-2-20_PRO — Lighting relay switch
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SIN-4-2-20_PRO").

import "local";

device(#{
    zigbee_model: ["SIN-4-2-20_PRO"],
    model: "SIN-4-2-20_PRO",
    vendor: "NodOn",
    description: "Lighting relay switch",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
        local::switch_type_on_off("l1"),
        local::switch_type_on_off("l2"),
    ],
});
