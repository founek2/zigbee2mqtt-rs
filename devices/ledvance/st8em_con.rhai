// LEDVANCE ST8EM-CON — SubstiTUBE connected advanced ultra output
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "ST8EM-CON").

device(#{
    zigbee_model: ["Connected Tube Value II", "TUBE_T8_CON_600_7.5W_840ZBV\u0000"],
    model: "ST8EM-CON",
    vendor: "LEDVANCE",
    description: "SubstiTUBE connected advanced ultra output",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
