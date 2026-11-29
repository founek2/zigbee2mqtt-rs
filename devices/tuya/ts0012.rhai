// Tuya TS0012 — Smart light switch - 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0012").

device(#{
    zigbee_model: ["TS0012", "ZG-302Z2"],
    model: "TS0012",
    vendor: "Tuya",
    description: "Smart light switch - 2 gang",
    white_label: [
        #{ vendor: "Vrey", model: "VR-X712U-0013" },
        #{ vendor: "TUYATEC", model: "GDKES-02TZXD" },
        #{ vendor: "Earda", model: "ESW-2ZAA-EU" },
        #{ vendor: "Moes", model: "ZS-US2-BK-MS" },
        #{ vendor: "Moes", model: "ZS-EUB_2gang", description: "Smart light switch - 2 gang", fingerprint: [#{ manufacturer_name: "_TZ3000_18ejxno0" }] },
    ],
    endpoints: #{ left: 1, right: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ backlight_mode_off_normal_inverted: true, endpoints: ["left", "right"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
