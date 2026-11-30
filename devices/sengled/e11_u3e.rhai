// Sengled E11-U3E — Element color plus B22
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E11-U3E").

device(#{
    zigbee_model: ["E11-U3E"],
    model: "E11-U3E",
    vendor: "Sengled",
    description: "Element color plus B22",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy"] } }),
    ],
});
