// DIYRuZ DIYRuZ_FreePad — DiY 8/12/20 button keypad
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "DIYRuZ_FreePad").

import "local";

device(#{
    zigbee_model: ["DIYRuZ_FreePad", "FreePadLeTV8"],
    model: "DIYRuZ_FreePad",
    vendor: "DIYRuZ",
    description: "DiY 8/12/20 button keypad",
    endpoints: #{ button_1: 1, button_2: 2, button_3: 3, button_4: 4, button_5: 5, button_6: 6, button_7: 7, button_8: 8, button_9: 9, button_10: 10, button_11: 11, button_12: 12, button_13: 13, button_14: 14, button_15: 15, button_16: 16, button_17: 17, button_18: 18, button_19: 19, button_20: 20 },

    exposes: [
        e::battery(),
        e::action(["*_single", "*_double", "*_triple", "*_quadruple", "*_release", "*_hold"]),
    ] + local::freepad_switch_exposes(20),

    from_zigbee: [
        local::fz_freepad_clicks(),
        local::fz_freepad_config(),
        fz::battery(),
    ],
    to_zigbee: [
        local::tz_freepad_on_off_config(),
    ],

    configure: local::configure_freepad(),
});
