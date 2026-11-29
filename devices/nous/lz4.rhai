// Nous LZ4 — Wireless switch button
// Port of the zigbee-herdsman-converters definition "TS0041" (src/devices/tuya.ts); LZ4 is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "LZ4", ..., ["_TZ3000_6km7djcm"])`.

device(#{
    fingerprint: [#{ model_id: "TS0041", manufacturer_name: "_TZ3000_6km7djcm" }],
    model: "LZ4",
    vendor: "Nous",
    description: "Wireless switch button",
    from_zigbee: [tuya::fz_on_off_action(), fz::battery()],
    extend: [tuya::base()],
    // tuya.configureMagicPacket (also run by tuyaBase), no battery reporting: it made devices
    // drop off the network every hour (Koenkk/zigbee2mqtt#8072)
    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
    exposes: [
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
        e::enum_("action", access::STATE, ["single", "double", "hold"]).with_description("Triggered action (e.g. a button click)").with_category("diagnostic"),
    ],
});
