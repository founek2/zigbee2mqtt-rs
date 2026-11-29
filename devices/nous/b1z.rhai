// Nous B1Z — 1 gang switch
// Port of the zigbee-herdsman-converters definition "TS0001" (src/devices/tuya.ts); B1Z is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "B1Z", ..., ["_TZ3000_ctftgjwb"])`.

device(#{
    fingerprint: [#{ model_id: "TS0001", manufacturer_name: "_TZ3000_ctftgjwb" }],
    model: "B1Z",
    vendor: "Nous",
    description: "1 gang switch",
    extend: [
        tuya::base(),
        tuya::on_off(#{
            power_on_behavior2: #{ if_manufacturer: ["_TZ3000_bzzgvet0", "_TZ3000_p26flek3"] },
            switch_type: #{ if_manufacturer: ["_TZ3000_bzzgvet0", "_TZ3000_p26flek3"] },
            backlight_mode_off_on: #{ if_manufacturer: ["_TZ3000_bzzgvet0", "_TZ3000_p26flek3"] },
            indicator_mode: #{ if_manufacturer: ["_TZ3000_p26flek3"] },
        }),
    ],
    configure: [
        // tuya.configureMagicPacket
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
