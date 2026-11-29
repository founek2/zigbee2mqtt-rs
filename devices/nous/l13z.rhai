// Nous L13Z — 2 gang switch
// Port of the zigbee-herdsman-converters definition "TS0002_basic" (src/devices/tuya.ts); L13Z is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "L13Z", ..., ["_TZ3000_ruxexjfz", ...])`.

device(#{
    fingerprint: [
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_ruxexjfz" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_hojntt34" },
    ],
    model: "L13Z",
    vendor: "Nous",
    description: "2 gang switch",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    extend: [
        tuya::base(),
        tuya::on_off(#{
            switch_type: true,
            endpoints: ["l1", "l2"],
            power_outage_memory: #{ unless_manufacturer: ["_TZ3210_6smingw0"] },
            on_off_countdown: #{ if_manufacturer: ["_TZ3000_hznzbl0x", "_TZ3210_6smingw0"] },
            indicator_mode: #{ if_manufacturer: ["_TZ3210_6smingw0"] },
            backlight_mode_off_on: #{ if_manufacturer: ["_TZ3210_6smingw0"] },
        }),
    ],
    configure: [
        // tuya.configureMagicPacket
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
    ],
});
