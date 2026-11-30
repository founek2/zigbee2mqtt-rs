// Sunricher SRP-ZG9105-CV — Constant voltage Zigbee LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SRP-ZG9105-CV").

device(#{
    zigbee_model: ["3986"],
    model: "SRP-ZG9105-CV",
    vendor: "Sunricher",
    description: "Constant voltage Zigbee LED driver",
    white_label: [
        #{ vendor: "LongLife LED", model: "3986" },
    ],

    extend: [
        light(#{ color_temp: #{ range: [160, 450] }, color: false, configure_reporting: true }),
    ],
});
