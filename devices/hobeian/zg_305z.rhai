// HOBEIAN ZG-305Z — 2 gang switch with USB
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-305Z").

device(#{
    zigbee_model: ["ZG-305Z"],
    model: "ZG-305Z",
    vendor: "HOBEIAN",
    description: "2 gang switch with USB",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power_on_behavior"],

    extend: [
        tuya::base(),
        tuya::on_off(#{ child_lock: true, endpoints: ["l1", "l2"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
