// Tuya TS0013 — Smart light switch - 3 gang without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0013").

device(#{
    zigbee_model: ["TS0013", "ZG-302Z3"],
    model: "TS0013",
    vendor: "Tuya",
    description: "Smart light switch - 3 gang without neutral wire",
    white_label: [
        #{ vendor: "TUYATEC", model: "GDKES-03TZXD" },
    ],
    endpoints: #{ left: 1, center: 2, right: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ backlight_mode_off_normal_inverted: true, endpoints: ["left", "center", "right"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::attempt([
            zcl::bind("genOnOff", #{ endpoint: 1 }),
            zcl::bind("genOnOff", #{ endpoint: 2 }),
            zcl::bind("genOnOff", #{ endpoint: 3 }),
        ]),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
