// Zemismart KES-606US-L4 — Smart light switch - 4 gang (US)
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "KES-606US-L4").

device(#{
    fingerprint: [
        #{ model_id: "TS0004", manufacturer_name: "_TZ3000_nsa76jai" },
        #{ model_id: "TS0004", manufacturer_name: "_TZ3000_a37eix1s" },
    ],
    model: "KES-606US-L4",
    vendor: "Zemismart",
    description: "Smart light switch - 4 gang (US)",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]] }),
        tuya::base(),
        tuya::on_off(#{ endpoints: ["l1", "l2", "l3", "l4"], power_on_behavior2: true, backlight_mode_off_on: true, indicator_mode: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
