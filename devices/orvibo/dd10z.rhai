// ORVIBO DD10Z — Smart spotlight
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "DD10Z").

device(#{
    zigbee_model: ["ccb9f56837ab41dcad366fb1452096b6", "250bccf66c41421b91b5e3242942c164", "af22cef59b2543d1be1dfab4f1c9c920"],
    model: "DD10Z",
    vendor: "ORVIBO",
    description: "Smart spotlight",
    disable_default_response: true,
    to_zigbee: [#{ key: ["brightness"],
           // the device doesn't support moveToLevelWithOnOff
           convert_set: |key, value, meta| #{
               actions: [zcl::command("genLevelCtrl", "moveToLevel", #{ level: to_number(value, "brightness"), transtime: 0, optionsMask: 0, optionsOverride: 0 }, #{ disable_response: true })],
               state: #{ brightness: value },
           },
           convert_get: |key, meta| [zcl::read("genLevelCtrl", ["currentLevel"])] }],

    extend: [
        light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
