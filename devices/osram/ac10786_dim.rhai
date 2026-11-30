// OSRAM AC10786-DIM — SMART+ classic E27 dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC10786-DIM").

device(#{
    zigbee_model: ["A60 DIM Z3"],
    model: "AC10786-DIM",
    vendor: "OSRAM",
    description: "SMART+ classic E27 dimmable",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
