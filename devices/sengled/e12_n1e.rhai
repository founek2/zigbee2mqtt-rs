// Sengled E12-N1E — Smart LED multicolor (BR30)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E12-N1E").

device(#{
    zigbee_model: ["E12-N1E"],
    model: "E12-N1E",
    vendor: "Sengled",
    description: "Smart LED multicolor (BR30)",
    ota: true,

    extend: [
        force_power_source("Mains (single phase)"),
        light(#{ effect: false, power_on_behavior: false, color_temp: #{ range: [154, 500] }, color: #{ modes: ["xy"] } }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
