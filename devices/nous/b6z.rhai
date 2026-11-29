// Nous B6Z — 1 gang switch
// Port of the zigbee-herdsman-converters definition "TS0001_switch_module" (src/devices/tuya.ts); B6Z is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "B6Z", ..., ["_TZ3000_qamj2vnn"])`.

device(#{
    fingerprint: [#{ model_id: "TS0001", manufacturer_name: "_TZ3000_qamj2vnn" }],
    model: "B6Z",
    vendor: "Nous",
    description: "1 gang switch",
    extend: [
        tuya::base(),
        tuya::on_off(#{
            switch_type: true,
            on_off_countdown: #{ unless_manufacturer: ["_TZ3000_xfxpoxe0"] },
            indicator_mode: #{ unless_manufacturer: ["_TZ3000_xfxpoxe0"] },
            power_outage_memory: true,
            backlight_mode_off_on: #{ if_manufacturer: ["_TZ3000_xfxpoxe0"] },
            inching_switch: #{ if_manufacturer: ["_TZ3000_afgzktgb"] },
        }),
    ],
    configure: [
        // tuya.configureMagicPacket
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
