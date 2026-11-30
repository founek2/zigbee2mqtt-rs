// Lonsonho X701A — 1 gang switch with backlight
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "X701A").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_t3s9qmmg" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_ehgouyvu" },
    ],
    model: "X701A",
    vendor: "Lonsonho",
    description: "1 gang switch with backlight",

    extend: [
        tuya::base(),
        tuya::on_off(#{ indicator_mode: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
