// Sengled E21-N1EA — Smart LED multicolor A19 bulb
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E21-N1EA").

device(#{
    zigbee_model: ["E21-N1EA"],
    model: "E21-N1EA",
    vendor: "Sengled",
    description: "Smart LED multicolor A19 bulb",
    ota: true,

    extend: [
        force_power_source("Mains (single phase)"),
        light(#{ effect: false, power_on_behavior: false, color_temp: #{ range: [154, 500] }, color: #{ modes: ["xy"] } }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
