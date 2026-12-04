// Sengled Z01-A19NAE26 — Element plus (A19)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "Z01-A19NAE26").

device(#{
    zigbee_model: ["Z01-A19NAE26"],
    model: "Z01-A19NAE26",
    vendor: "Sengled",
    description: "Element plus (A19)",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false, color_temp: #{ range: [154, 500] } }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
