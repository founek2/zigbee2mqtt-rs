// Phoscon Hive — Battery powered smart LED light
// Port of the zigbee-herdsman-converters definition (src/devices/dresden_elektronik.ts, "Hive").

device(#{
    zigbee_model: ["Hive"],
    model: "Hive",
    vendor: "Phoscon",
    description: "Battery powered smart LED light",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true }),
        battery(),
    ],
});
