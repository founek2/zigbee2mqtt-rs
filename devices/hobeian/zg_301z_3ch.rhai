// HOBEIAN ZG-301Z-3CH — 3 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-301Z-3CH").

device(#{
    zigbee_model: ["ZG-301Z-3CH"],
    model: "ZG-301Z-3CH",
    vendor: "HOBEIAN",
    description: "3 gang switch module",
    endpoints: #{ l1: 1, l2: 2, l3: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ endpoints: ["l1", "l2", "l3"], switch_type: true, power_outage_memory: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
    ],
});
