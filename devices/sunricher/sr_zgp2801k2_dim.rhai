// Sunricher SR-ZGP2801K2-DIM — Pushbutton transmitter module (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
import "green_power";

device(#{
    fingerprint: [
        #{ model_id: "GreenPower_2", ieee_addr: "^0x00000000010.....$" },
        #{ model_id: "GreenPower_2", ieee_addr: "^0x0000000001b.....$" },
    ],
    model: "SR-ZGP2801K2-DIM",
    vendor: "Sunricher",
    description: "Pushbutton transmitter module",
    from_zigbee: [green_power::converter(#{ "33": "press_on", "32": "press_off", "52": "release",
                                            "53": "hold_on", "54": "hold_off" })],
    exposes: [e::action(["press_on", "press_off", "hold_on", "hold_off", "release"])],
});
