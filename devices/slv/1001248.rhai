// SLV 1001248 — VALETO CCT LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/slv.ts, "1001248").

device(#{
    zigbee_model: ["1001248", "ZBT-ColorTemperature-Panel"],
    model: "1001248",
    vendor: "SLV",
    description: "VALETO CCT LED driver",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
