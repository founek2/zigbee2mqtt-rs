// AwoX EPIR_Zm — Connect-Z motion (PIR) sensor
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "EPIR_Zm").

device(#{
    zigbee_model: ["EPIR_Zm"],
    model: "EPIR_Zm",
    vendor: "AwoX",
    description: "Connect-Z motion (PIR) sensor",
    white_label: [
        #{ vendor: "EGLO", model: "99106" },
    ],

    extend: [
        battery(),
        occupancy(),
        commands_on_off(),
        commands_level_ctrl(),
    ],
});
