// Develco Co019 — Smart relay 16A
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "Co019").

device(#{
    zigbee_model: ["Co019"],
    model: "Co019",
    vendor: "Develco",
    description: "Smart relay 16A",
    white_label: [
        #{ vendor: "Futurehome", model: "FH9047" },
    ],
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(),
    ],
});
