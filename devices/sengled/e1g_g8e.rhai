// Sengled E1G-G8E — Multicolor light strip (2M)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E1G-G8E").

device(#{
    zigbee_model: ["E1G-G8E"],
    model: "E1G-G8E",
    vendor: "Sengled",
    description: "Multicolor light strip (2M)",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy"] } }),
    ],
});
