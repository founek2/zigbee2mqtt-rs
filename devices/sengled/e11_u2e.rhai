// Sengled E11-U2E — Element color plus E27
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E11-U2E").

device(#{
    zigbee_model: ["E11-U2E"],
    model: "E11-U2E",
    vendor: "Sengled",
    description: "Element color plus E27",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy"] } }),
    ],
});
