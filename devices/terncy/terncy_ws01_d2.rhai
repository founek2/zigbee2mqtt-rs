// TERNCY TERNCY-WS01-D2 — 2-gang neutral wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/terncy.ts, "TERNCY-WS01-D2").

import "local";

device(#{
    zigbee_model: ["TERNCY-WS01-D2"],
    model: "TERNCY-WS01-D2",
    vendor: "TERNCY",
    description: "2-gang neutral wall switch",
    from_zigbee: [local::fz_action([["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]], true), local::fz_ws01_switch_config([["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]])],
    to_zigbee: local::tz_switch_config(),
    exposes: |device, options| local::ws01_exposes(2),
    extend: [
        local::aduro_smart_cluster(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
    ],
    multi_endpoint: true,
});
