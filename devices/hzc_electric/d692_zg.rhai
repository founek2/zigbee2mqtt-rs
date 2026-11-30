// HZC Electric D692-ZG — Rotary dimmer with screen
// Port of the zigbee-herdsman-converters definition (src/devices/hzc_electric.ts, "D692-ZG").

device(#{
    zigbee_model: ["Meter-Dimmer-Switch-ZB3.0"],
    model: "D692-ZG",
    vendor: "HZC Electric",
    description: "Rotary dimmer with screen",

    extend: [
        light(#{ effect: false, configure_reporting: true, power_on_behavior: false }),
        electricity_meter(#{ voltage: false, current: false, configure_reporting: true }),
    ],
});
