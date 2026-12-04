// Tuya TS0043 — Wireless switch with 3 buttons
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0043").

device(#{
    zigbee_model: ["TS0043"],
    model: "TS0043",
    vendor: "Tuya",
    description: "Wireless switch with 3 buttons",
    white_label: [
        #{ vendor: "Smart9", model: "S9TSZGB" },
        #{ vendor: "Lonsonho", model: "TS0043" },
        #{ vendor: "LoraTap", model: "SS600ZB" },
        #{ vendor: "Moes", model: "ZT-YK03", description: "Wireless switch with 3 buttons", fingerprint: [#{ manufacturer_name: "_TZ3000_1kmurvlx" }] },
    ],

    exposes: [
        e::battery(),
        e::action(["1_single", "1_double", "1_hold", "2_single", "2_double", "2_hold", "3_single", "3_double", "3_hold"]),
    ],

    from_zigbee: [tuya::fz_on_off_action(), fz::battery()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
