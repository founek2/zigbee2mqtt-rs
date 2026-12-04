// Sengled E1F-N5E — Element color plus E12
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E1F-N5E").

device(#{
    zigbee_model: ["E1F-N5E"],
    model: "E1F-N5E",
    vendor: "Sengled",
    description: "Element color plus E12",
    ota: true,

    extend: [
        force_power_source("Mains (single phase)"),
        light(#{ effect: false, power_on_behavior: false, color_temp: #{ range: [154, 500] }, color: #{ modes: ["xy"] } }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
