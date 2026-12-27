// Tuya TS0041 — Wireless switch with 1 button
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts). It matches every
// TS0041 by its zigbee model; the whitelabel Nous LZ4 (`_TZ3000_6km7djcm`) is `crates/devices/definitions/nous/lz4.rhai`.

device(#{
    zigbee_model: ["TS0041"],
    model: "TS0041",
    vendor: "Tuya",
    description: "Wireless switch with 1 button",
    white_label: [
        #{ vendor: "Smart9", model: "S9TSZGB" },
        #{ vendor: "Lonsonho", model: "TS0041" },
        #{ vendor: "Benexmart", model: "ZM-sui1" },
        #{ vendor: "Tuya", model: "SH-SC07", description: "Button scene switch", fingerprint: [#{ model_id: "TS0041", manufacturer_name: "_TZ3000_mrpevh8p" }, #{ model_id: "TS0041", manufacturer_name: "_TZ3000_5bpeda8u" }, #{ model_id: "TS0041", manufacturer_name: "_TZ3000_b4awzgct" }] },
        #{ vendor: "Tuya", model: "MINI-ZSB", description: "Smart button", fingerprint: [#{ model_id: "TS0041", manufacturer_name: "_TZ3000_qgwcxxws" }] },
        #{ vendor: "Marmitek", model: "Push_LE", description: "Smart switch", fingerprint: [#{ model_id: "TS0041", manufacturer_name: "_TZ3000_4upl1fcj" }] },
        #{ vendor: "Moes", model: "ZT-YK01", description: "Wireless switch with 1 button", fingerprint: [#{ model_id: "TS0041", manufacturer_name: "_TZ3000_filhl5b7" }] },
    ],
    from_zigbee: [tuya::fz_on_off_action(), fz::battery()],
    extend: [tuya::base()],
    // tuya.configureMagicPacket (also run by tuyaBase), no battery reporting: it made devices
    // drop off the network every hour (Koenkk/zigbee2mqtt#8072)
    configure: [
        tuya::configure_magic_packet(),
    ],
    exposes: [
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
        e::enum_("action", access::STATE, ["single", "double", "hold"]).with_description("Triggered action (e.g. a button click)").with_category("diagnostic"),
    ],
});
