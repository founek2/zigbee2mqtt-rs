// HOFTRONIC HD300W-ZB — Rotary smart zigbee LED dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/hoftronic.ts, "HD300W-ZB").

device(#{
    zigbee_model: ["HD300W-ZB"],
    model: "HD300W-ZB",
    vendor: "HOFTRONIC",
    description: "Rotary smart zigbee LED dimmer",
    ota: true,

    extend: [
        light(#{ configure_reporting: true, power_on_behavior: true, turns_off_at_brightness_1: true, effect: false }),
        identify(),
    ],
});
