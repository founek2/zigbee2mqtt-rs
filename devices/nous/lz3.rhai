// Nous LZ3 — Smart water/gas valve
// Port of the zigbee-herdsman-converters definition "TS0011" (src/devices/tuya.ts); LZ3 is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "LZ3", ..., ["_TZ3000_abjodzas"])`.

device(#{
    fingerprint: [#{ model_id: "TS0011", manufacturer_name: "_TZ3000_abjodzas" }],
    model: "LZ3",
    vendor: "Nous",
    description: "Smart water/gas valve",
    extend: [tuya::base(), tuya::on_off(#{ backlight_mode_off_normal_inverted: true })],
    configure: [
        // tuya.configureMagicPacket
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        // reports itself as battery powered (Koenkk/zigbee2mqtt#6190)
        zcl::set_power_source("Mains (single phase)"),
    ],
});
