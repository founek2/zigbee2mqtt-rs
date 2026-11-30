// Aurora Lighting AU-A1VG125Z5E/19 — AOne 4W smart dimmable G125 lamp 1900K
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1VG125Z5E/19").

device(#{
    zigbee_model: ["FWG125Bulb50AU"],
    model: "AU-A1VG125Z5E/19",
    vendor: "Aurora Lighting",
    description: "AOne 4W smart dimmable G125 lamp 1900K",

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
