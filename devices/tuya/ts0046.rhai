// Tuya TS0046 — Wireless switch with 6 buttons
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0046").

device(#{
    zigbee_model: ["TS0046"],
    model: "TS0046",
    vendor: "Tuya",
    description: "Wireless switch with 6 buttons",
    white_label: [
        #{ vendor: "LoraTap", model: "SS9600ZB" },
    ],

    exposes: [
        e::battery(),
        e::action(["1_single", "1_double", "1_hold", "2_single", "2_double", "2_hold", "3_single", "3_double", "3_hold", "4_single", "4_double", "4_hold", "5_single", "5_double", "5_hold", "6_single", "6_double", "6_hold"]),
    ],

    from_zigbee: [tuya::fz_on_off_action(), fz::battery()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
