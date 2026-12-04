// Tuya TS0041 — Wireless switch with 1 button
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts). It matches every
// TS0041 by its zigbee model; the whitelabel Nous LZ4 (`_TZ3000_6km7djcm`) is `devices/nous/lz4.rhai`.

fn white_label(vendor, model, description, manufacturers) {
    #{
        vendor: vendor,
        model: model,
        description: description,
        fingerprint: manufacturers.map(|m| #{ model_id: "TS0041", manufacturer_name: m }),
    }
}

device(#{
    zigbee_model: ["TS0041"],
    model: "TS0041",
    vendor: "Tuya",
    description: "Wireless switch with 1 button",
    white_label: [
        #{ vendor: "Smart9", model: "S9TSZGB" },
        #{ vendor: "Lonsonho", model: "TS0041" },
        #{ vendor: "Benexmart", model: "ZM-sui1" },
        white_label("Tuya", "SH-SC07", "Button scene switch", ["_TZ3000_mrpevh8p", "_TZ3000_5bpeda8u", "_TZ3000_b4awzgct"]),
        white_label("Tuya", "MINI-ZSB", "Smart button", ["_TZ3000_qgwcxxws"]),
        white_label("Marmitek", "Push_LE", "Smart switch", ["_TZ3000_4upl1fcj"]),
        white_label("Moes", "ZT-YK01", "Wireless switch with 1 button", ["_TZ3000_filhl5b7"]),
    ],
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
