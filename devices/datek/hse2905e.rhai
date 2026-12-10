// Datek HSE2905E — Datek Eva AMS HAN power-meter sensor
// Port of the zigbee-herdsman-converters definition (src/devices/datek.ts, "HSE2905E").

import "local";

device(#{
    zigbee_model: ["Meter Reader"],
    model: "HSE2905E",
    vendor: "Datek",
    description: "Datek Eva AMS HAN power-meter sensor",
    ota: true,

    from_zigbee: [fz::hw_version(), local::fz_metering_datek()],

    extend: [
        electricity_meter(#{ cluster: "metering", fz_metering: false, produced_energy: true }),
        electricity_meter(#{ cluster: "electrical", three_phase: true, power: false }),
        temperature(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["hwVersion"], #{ endpoint: 1 })),
    ],
});
