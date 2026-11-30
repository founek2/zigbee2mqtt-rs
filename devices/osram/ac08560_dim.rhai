// OSRAM AC08560-DIM — SMART+ LED PAR16 GU10
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC08560-DIM").

device(#{
    zigbee_model: ["PAR16 DIM Z3"],
    model: "AC08560-DIM",
    vendor: "OSRAM",
    description: "SMART+ LED PAR16 GU10",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
