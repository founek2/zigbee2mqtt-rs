// Nova Digital SA-4W — Safira smart light switch - 4 gang
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SA-4W").

device(#{
    fingerprint: [
        #{ model_id: "TS0004", manufacturer_name: "_TZ3210_iymfxdis" },
    ],
    model: "SA-4W",
    vendor: "Nova Digital",
    description: "Safira smart light switch - 4 gang",

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]] }),
        tuya::on_off(#{ backlight_mode_off_on: true, power_on_behavior3: true, endpoints: ["l1", "l2", "l3", "l4"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 4 }),
    ],
});
