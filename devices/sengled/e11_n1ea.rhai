// Sengled E11-N1EA — Element plus color (A19)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E11-N1EA").

device(#{
    zigbee_model: ["E11-N1EA"],
    model: "E11-N1EA",
    vendor: "Sengled",
    description: "Element plus color (A19)",
    ota: true,

    extend: [
        force_power_source("Mains (single phase)"),
        light(#{ effect: false, power_on_behavior: false, color_temp: #{ range: [154, 500] }, color: #{ modes: ["xy"] } }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
