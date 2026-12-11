// TERNCY TERNCY-WS07-D3 — 3-gang neutral wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/terncy.ts, "TERNCY-WS07-D3").

import "local";

device(#{
    fingerprint: [#{ model_id: "TERNCY-WS07-D3", manufacturer_name: "Xiaoyan" }],
    model: "TERNCY-WS07-D3",
    vendor: "TERNCY",
    description: "3-gang neutral wall switch",
    from_zigbee: [local::fz_action([["l1", 1], ["l2", 2], ["l3", 3]], false)],
    to_zigbee: local::tz_switch_config(),
    exposes: local::ws07_exposes(),
    extend: [
        local::aduro_smart_cluster(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3"] }),
    ],
});
