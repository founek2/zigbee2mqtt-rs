// HOBEIAN ZG-301Z — Wall switch module
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-301Z").

device(#{
    zigbee_model: ["ZG-301Z"],
    model: "ZG-301Z",
    vendor: "HOBEIAN",
    description: "Wall switch module",

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
