// Iluminize 5123.1110 — Zigbee 3.0 controller with adjustable current 250-1500mA, max. 50W / 48V SELV
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5123.1110").

device(#{
    zigbee_model: ["5123.1110"],
    model: "5123.1110",
    vendor: "Iluminize",
    description: "Zigbee 3.0 controller with adjustable current 250-1500mA, max. 50W / 48V SELV",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
