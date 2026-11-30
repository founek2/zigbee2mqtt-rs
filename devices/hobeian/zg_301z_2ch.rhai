// HOBEIAN ZG-301Z-2CH — 2 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-301Z-2CH").

device(#{
    zigbee_model: ["ZG-301Z-2CH"],
    model: "ZG-301Z-2CH",
    vendor: "HOBEIAN",
    description: "2 gang switch module",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ endpoints: ["l1", "l2"], switch_type: true, power_outage_memory: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
    ],
});
