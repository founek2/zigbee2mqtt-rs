// Feibit FMRC209W — 2-Button Dimmer Switch
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "FMRC209W").

device(#{
    zigbee_model: ["FZT56-ZRC09FB1.7"],
    model: "FMRC209W",
    vendor: "Feibit",
    description: "2-Button Dimmer Switch",

    extend: [
        battery(),
        identify(),
        commands_on_off(),
        commands_level_ctrl(),
    ],
});
