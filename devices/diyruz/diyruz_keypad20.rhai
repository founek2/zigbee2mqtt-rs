// DIYRuZ DIYRuZ_KEYPAD20 — DiY 20 button keypad
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "DIYRuZ_KEYPAD20").

import "local";

device(#{
    zigbee_model: ["DIYRuZ_KEYPAD20"],
    model: "DIYRuZ_KEYPAD20",
    vendor: "DIYRuZ",
    description: "DiY 20 button keypad",
    endpoints: #{ btn_1: 1, btn_2: 2, btn_3: 3, btn_4: 4, btn_5: 5, btn_6: 6, btn_7: 7, btn_8: 8, btn_9: 9, btn_10: 10, btn_11: 11, btn_12: 12, btn_13: 13, btn_14: 14, btn_15: 15, btn_16: 16, btn_17: 17, btn_18: 18, btn_19: 19, btn_20: 20 },

    exposes: [
        e::battery(),
    ],

    from_zigbee: [#{ cluster: "genOnOff", types: ["readResponse", "attributeReport"],
           // the button is the endpoint's name
           convert: |msg, meta| {
               let button = msg.endpoint_name;
               if button == () { return (); }
               let result = #{};
               result[button] = msg.data.onOff == 1;
               result
           } }, local::fz_keypad20_battery()],
});
