// Namron 89665 — LED Strip RGB+W (5m) IP20
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "89665").

device(#{
    zigbee_model: ["89665"],
    model: "89665",
    vendor: "Namron",
    description: "LED Strip RGB+W (5m) IP20",

    extend: [
        light(#{ color_temp: #{  }, color: true, turns_off_at_brightness_1: true }),
    ],
});
