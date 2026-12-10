// Salus Controls SP600 — Smart plug (UK socket)
// Port of the zigbee-herdsman-converters definition (src/devices/salus_controls.ts, "SP600").

import "local";

device(#{
    zigbee_model: ["SP600"],
    model: "SP600",
    vendor: "Salus Controls",
    description: "Smart plug (UK socket)",
    ota: true,

    from_zigbee: [local::fz_sp600_power()],

    extend: [
        on_off(),
        electricity_meter(#{ cluster: "metering", fz_metering: false }),
    ],
});
